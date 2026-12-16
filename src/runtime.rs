//! Pure host-side models; these are not Win32/NT API implementations.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ArgLocation { Register(&'static str), Stack(u32) }

/// Integer/pointer positional arguments at callee entry, not floats or variadics.
/// The first x64 stack argument follows return address + 32-byte shadow space.
pub fn integer_arg(x64: bool, index: u32) -> Option<ArgLocation> {
    if x64 {
        match index {
            0 => Some(ArgLocation::Register("RCX")),
            1 => Some(ArgLocation::Register("RDX")),
            2 => Some(ArgLocation::Register("R8")),
            3 => Some(ArgLocation::Register("R9")),
            n => (n-4).checked_mul(8)?.checked_add(40).map(ArgLocation::Stack),
        }
    } else {
        index.checked_mul(4)?.checked_add(4).map(ArgLocation::Stack)
    }
}

#[derive(Default)]
pub struct Handles {
    next: u64,
    live: std::collections::BTreeMap<u64,u32>,
}
impl Handles {
    pub fn open(&mut self, value: u32) -> Option<u64> {
        if self.live.len() >= 4096 { return None; }
        self.next = self.next.checked_add(1)?;
        self.live.insert(self.next,value);
        Some(self.next)
    }
    pub fn get(&self, handle: u64) -> Option<u32> { self.live.get(&handle).copied() }
    pub fn close(&mut self, handle: u64) -> bool { self.live.remove(&handle).is_some() }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Edition { Core, Gaming, Lite, Professional, Mobile, Ultra }
impl Edition {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "core" => Some(Self::Core), "gaming" => Some(Self::Gaming),
            "lite" => Some(Self::Lite), "professional" => Some(Self::Professional),
            "mobile" => Some(Self::Mobile), "ultra" => Some(Self::Ultra), _ => None,
        }
    }
    /// Requested capabilities only. No profile grants host access.
    pub fn wants_graphics(self) -> bool { matches!(self,Self::Gaming|Self::Professional|Self::Mobile|Self::Ultra) }
}
