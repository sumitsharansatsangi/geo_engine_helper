use std::fmt;

#[derive(Debug)]
pub enum GeoError {

    FileReadError(String),

    JsonParseError(String),

    MissingFeatures,

    InvalidGeometry,

    MissingCoordinates,

    SerializationError(String),

    WriteError(String),
}

impl fmt::Display for GeoError {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        match self {

            GeoError::FileReadError(e) =>
                write!(f,"Failed to read GeoJSON file: {}",e),

            GeoError::JsonParseError(e) =>
                write!(f,"Failed to parse GeoJSON JSON: {}",e),

            GeoError::MissingFeatures =>
                write!(f,"GeoJSON does not contain 'features' array"),

            GeoError::InvalidGeometry =>
                write!(f,"Feature contains unsupported geometry type"),

            GeoError::MissingCoordinates =>
                write!(f,"Geometry missing coordinates"),

            GeoError::SerializationError(e) =>
                write!(f,"Failed to serialize GeoDB: {}",e),

            GeoError::WriteError(e) =>
                write!(f,"Failed writing geo.db: {}",e),
        }
    }
}

impl std::error::Error for GeoError {}
