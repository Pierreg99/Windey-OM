//! Strict, bounded subset of PE32 and PE32+; no native guest execution.
pub const MAX_FILE: usize = 16 * 1024 * 1024;
pub const MAX_IMAGE: u32 = 64 * 1024 * 1024;
pub type Result<T> = std::result::Result<T, &'static str>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch { X86, X64 }

#[derive(Debug)]
pub struct Image {
    pub arch: Arch,
    pub image_base: u64,
    pub entry_rva: u32,
    pub image_size: u32,
    pub code_offset: usize,
    pub code_len: usize,
}
fn bytes(d: &[u8], p: usize, n: usize) -> Result<&[u8]> {
    d.get(p..p.checked_add(n).ok_or("offset overflow")?).ok_or("truncated")
}
fn u16le(d: &[u8], p: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(bytes(d,p,2)?.try_into().map_err(|_| "u16")?))
}
fn u32le(d: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(bytes(d,p,4)?.try_into().map_err(|_| "u32")?))
}
fn u64le(d: &[u8], p: usize) -> Result<u64> {
    Ok(u64::from_le_bytes(bytes(d,p,8)?.try_into().map_err(|_| "u64")?))
}
fn overlaps(a: (u32,u32), b: (u32,u32)) -> bool { a.0 < b.1 && b.0 < a.1 }
fn align_up(n: u32, a: u32) -> Result<u32> {
    Ok(n.checked_add(a-1).ok_or("alignment overflow")? & !(a-1))
}

pub fn inspect(d: &[u8]) -> Result<Image> {
    if d.len() > MAX_FILE || bytes(d,0,2)? != b"MZ" { return Err("DOS header"); }
    let p = u32le(d,60)? as usize;
    if p < 64 || bytes(d,p,4)? != b"PE\0\0" { return Err("PE signature"); }
    bytes(d,p,24)?;
    let count = u16le(d,p+6)? as usize;
    let size = u16le(d,p+20)? as usize;
    let flags = u16le(d,p+22)?;
    if !(1..=96).contains(&count) || flags & 2 == 0 || flags & 0x2000 != 0 { return Err("COFF flags or count"); }
    let o = p+24;
    let opt = bytes(d,o,size)?;
    let (arch, base, dir) = match (u16le(d,p+4)?,u16le(opt,0)?) {
        (0x14c,0x10b) => (Arch::X86,u32le(opt,28)? as u64,92),
        (0x8664,0x20b) => (Arch::X64,u64le(opt,24)?,108),
        _ => return Err("machine/magic mismatch"),
    };
    let entry = u32le(opt,16)?;
    let sa = u32le(opt,32)?;
    let fa = u32le(opt,36)?;
    let image = u32le(opt,56)?;
    let headers = u32le(opt,60)?;
    if !sa.is_power_of_two() || !fa.is_power_of_two() || !(512..=65536).contains(&fa)
        || sa < 4096 || sa < fa || image == 0 || image > MAX_IMAGE
        || image % sa != 0 || headers == 0 || headers % fa != 0 || headers > image
        || base % 65536 != 0 || base.checked_add(image as u64).is_none()
        || (arch == Arch::X86 && base + image as u64 > (1u64<<32))
        { return Err("unsupported image alignment or bounds"); }
    let dirs = u32le(opt,dir)? as usize;
    if dirs > 16 || dir+4+dirs*8 > size { return Err("directory count"); }
    for i in 0..dirs {
        if u64le(opt,dir+4+8*i)? != 0 { return Err("data directories unsupported"); }
    }
    let table = o+size;
    bytes(d,table,40*count)?;
    if table+40*count > headers as usize || headers as usize > d.len() { return Err("header bounds"); }
    let mut virtuals = Vec::new();
    let mut raws = Vec::new();
    let mut found = None;
    for i in 0..count {
        let s = table+40*i;
        let vs = u32le(d,s+8)?;
        let va = u32le(d,s+12)?;
        let rs = u32le(d,s+16)?;
        let raw = u32le(d,s+20)?;
        let flags = u32le(d,s+36)?;
        let span = vs.max(rs);
        if span == 0 || va % sa != 0 || va < align_up(headers,sa)? { return Err("section RVA"); }
        let end = va.checked_add(align_up(span,sa)?).ok_or("section overflow")?;
        if end > image || virtuals.iter().any(|&v| overlaps(v,(va,end))) { return Err("virtual section overlap/bounds"); }
        virtuals.push((va,end));
        if rs != 0 {
            let rend = raw.checked_add(rs).ok_or("raw overflow")?;
            if raw < headers || raw % fa != 0 || rs % fa != 0 || rend as usize > d.len()
                || raws.iter().any(|&v| overlaps(v,(raw,rend))) { return Err("raw overlap/bounds"); }
            raws.push((raw,rend));
        }
        if va <= entry && entry < end {
            let delta = entry-va;
            let file_span = vs.min(rs);
            if delta >= file_span || flags & 0x20000000 == 0 || flags & 0x80000000 != 0 {
                return Err("entry must be file-backed RX");
            }
            found = Some(((raw+delta) as usize,(file_span-delta) as usize));
        }
    }
    let (code_offset,code_len) = found.ok_or("no entry")?;
    Ok(Image { arch, image_base:base, entry_rva:entry, image_size:image, code_offset,code_len })
}

pub fn execute(d: &[u8]) -> Result<u64> {
    let image = inspect(d)?;
    let code = bytes(d,image.code_offset,image.code_len)?;
    match code {
        [0xb8,a,b,c,e,0xc3,..] => Ok(u32::from_le_bytes([*a,*b,*c,*e]) as u64),
        [0x48,0xb8,a,b,c,e,f,g,h,i,0xc3,..] if image.arch == Arch::X64 =>
            Ok(u64::from_le_bytes([*a,*b,*c,*e,*f,*g,*h,*i])),
        _ => Err("unsupported demo opcode sequence"),
    }
}
