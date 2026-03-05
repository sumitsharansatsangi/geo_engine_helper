use memmap2::Mmap;
use std::fs::File;
use std::path::Path;

use rkyv::Archived;

use super::model::{Country, GeoDB};

pub struct GeoEngine {
    mmap: Mmap,
}

impl GeoEngine {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let file = File::open(path)
            .map_err(|e| format!("Failed to open geo.db: {}", e))?;

        let mmap =
            unsafe { Mmap::map(&file).map_err(|e| format!("Failed to mmap geo.db: {}", e))? };

        Ok(Self { mmap })
    }

    pub fn countries(&self) -> &Archived<Vec<Country>> {
        let db: &Archived<GeoDB> = unsafe { rkyv::access_unchecked(&self.mmap) };
        &db.countries
    }
}
