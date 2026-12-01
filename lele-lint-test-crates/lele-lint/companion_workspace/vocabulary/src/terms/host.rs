use crate::terms::Orphan;

pub struct Host { orphan: Orphan, stray: Stray }
pub struct Stray(pub u8);
