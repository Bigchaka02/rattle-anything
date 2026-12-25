use std::collections::BTreeSet;

use super::Family;

#[derive(Debug, Default)]
pub struct Surface {
    pub found: Vec<Found>,
    pub unresolved: Vec<UnresolvedInFile>,
    pub recognised: BTreeSet<(Family, String)>,
    pub unknown_packages: Vec<(String, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub family: Family,
    pub name: String,
    pub line: u32,
    pub scope: Option<String>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedInFile {
    pub family: Family,
    pub line: u32,
    pub reason: String,
}
