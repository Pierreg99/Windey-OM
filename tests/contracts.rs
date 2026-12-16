use windey::{pe::{inspect,execute,Arch},runtime::{integer_arg,ArgLocation,Handles,Edition}};
fn w16(d:&mut [u8],p:usize,n:u16){d[p..p+2].copy_from_slice(&n.to_le_bytes());}
fn w32(d:&mut [u8],p:usize,n:u32){d[p..p+4].copy_from_slice(&n.to_le_bytes());}
fn w64(d:&mut [u8],p:usize,n:u64){d[p..p+8].copy_from_slice(&n.to_le_bytes());}
fn fixture(x64:bool)->Vec<u8>{
    let mut d=vec![0;1024];
    d[..2].copy_from_slice(b"MZ"); w32(&mut d,60,64);
    d[64..68].copy_from_slice(b"PE\0\0");
    w16(&mut d,68,if x64{0x8664}else{0x14c}); w16(&mut d,70,1);
    let opt=if x64{112}else{96};
    w16(&mut d,84,opt as u16); w16(&mut d,86,2);
    w16(&mut d,88,if x64{0x20b}else{0x10b}); w32(&mut d,104,4096);
    if x64 {w64(&mut d,112,0x140000000);} else {w32(&mut d,116,0x400000);}
    w32(&mut d,120,4096); w32(&mut d,124,512);
    w32(&mut d,144,8192); w32(&mut d,148,512);
    let s=88+opt;
    w32(&mut d,s+8,if x64{11}else{6}); w32(&mut d,s+12,4096);
    w32(&mut d,s+16,512); w32(&mut d,s+20,512); w32(&mut d,s+36,0x60000020);
    if x64 {d[512..523].copy_from_slice(&[0x48,0xb8,1,2,3,4,5,6,7,8,0xc3]);}
    else {d[512..518].copy_from_slice(&[0xb8,42,0,0,0,0xc3]);}
    d
}
#[test] fn pe32(){let d=fixture(false);assert_eq!(inspect(&d).unwrap().arch,Arch::X86);assert_eq!(execute(&d),Ok(42));}
#[test] fn pe64(){let d=fixture(true);assert_eq!(inspect(&d).unwrap().arch,Arch::X64);assert_eq!(execute(&d),Ok(0x0807060504030201));}
#[test] fn all_prefixes(){for x in [false,true]{let d=fixture(x);for i in 0..d.len(){assert!(inspect(&d[..i]).is_err());}}}
#[test] fn machine_mismatch(){let mut d=fixture(true);w16(&mut d,68,0x14c);assert!(inspect(&d).is_err());}
#[test] fn bad_alignment(){let mut d=fixture(false);w32(&mut d,124,3);assert!(inspect(&d).is_err());}
#[test] fn bad_raw_range(){let mut d=fixture(false);w32(&mut d,204,0xfffffe00);assert!(inspect(&d).is_err());}
#[test] fn writable_entry(){let mut d=fixture(false);w32(&mut d,220,0xe0000020);assert!(inspect(&d).is_err());}
#[test] fn overlapping_sections(){let mut d=fixture(false);w16(&mut d,70,2);d.copy_within(184..224,224);assert!(inspect(&d).is_err());}
#[test] fn bad_opcode(){let mut d=fixture(true);d[512]=0xcc;assert!(execute(&d).is_err());}
#[test] fn bad_directory_count(){let mut d=fixture(true);w32(&mut d,196,1);assert!(inspect(&d).is_err());}
#[test] fn abi(){assert_eq!(integer_arg(true,0),Some(ArgLocation::Register("RCX")));assert_eq!(integer_arg(true,4),Some(ArgLocation::Stack(40)));assert_eq!(integer_arg(false,3),Some(ArgLocation::Stack(16)));assert_eq!(integer_arg(true,u32::MAX),None);}
#[test] fn handles(){let mut h=Handles::default();let a=h.open(3).unwrap();assert_eq!(h.get(a),Some(3));assert!(h.close(a));assert!(!h.close(a));assert_eq!(h.get(a),None);assert_ne!(h.open(3),Some(a));}
#[test] fn handle_budget(){let mut h=Handles::default();for _ in 0..4096{assert!(h.open(0).is_some());}assert!(h.open(0).is_none());}
#[test] fn editions(){for e in ["core","gaming","lite","professional","mobile","ultra"]{assert!(Edition::parse(e).is_some());}assert!(Edition::parse("unknown").is_none());assert!(!Edition::Core.wants_graphics());assert!(Edition::Ultra.wants_graphics());}
