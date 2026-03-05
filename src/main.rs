mod geo;

use std::{fs, path::Path};

use geo::error::GeoError;
use geo::index::SpatialIndex;
use geo::loader::load_geojson;
use geo::lookup::find_country;
use geo::runtime::GeoEngine;

fn main() {
    if std::env::args().any(|arg| arg == "--build") {
        match build_db() {
            Ok(()) => println!("geo.db created successfully"),
            Err(e) => eprintln!("ERROR: {}", e),
        }
        return;
    }

    if std::env::args().any(|arg| arg == "--build-states") {
        match build_states_db() {
            Ok(()) => println!("state_in.db created successfully"),
            Err(e) => eprintln!("ERROR: {}", e),
        }
        return;
    }

    if std::env::args().any(|arg| arg == "--build-states-simplified") {
        match build_states_simplified_db() {
            Ok(()) => println!("state_in.db created successfully"),
            Err(e) => eprintln!("ERROR: {}", e),
        }
        return;
    }

    let engine = GeoEngine::open("geo.db").expect("geo db load failed");

    let index = SpatialIndex::build(engine.countries());

    let lat = 25.25;
    let lon = 87.04;

    if let Some(country) = find_country(lat, lon, &index) {
        println!("Country: {}", country.name);

        let is_india = (country.iso2[0] == b'I' && country.iso2[1] == b'N')
            || country.name.to_string().eq_ignore_ascii_case("india");

        if is_india {
            match GeoEngine::open("state_in.db") {
                Ok(state_engine) => {
                    let state_index = SpatialIndex::build(state_engine.countries());

                    if let Some(state) = find_country(lat, lon, &state_index) {
                        println!("State: {}", state.name);
                    } else {
                        println!("State not found");
                    }
                }
                Err(e) => {
                    eprintln!("State lookup skipped: {}. Build with --build-states-simplified", e);
                }
            }
        }
    } else {
        println!("Country not found");
    }
}

fn build_db() -> Result<(), GeoError> {
    let db = load_geojson("countries.json")?;
    println!("Serializing database...");

    let buf = rkyv::to_bytes::<rkyv::rancor::Error>(&db)
        .map_err(|e| GeoError::SerializationError(e.to_string()))?;

    fs::write("geo.db", &buf).map_err(|e| GeoError::WriteError(e.to_string()))?;
    Ok(())
}

fn build_states_db() -> Result<(), GeoError> {
    let source = if Path::new("states_india.geojson").exists() {
        "states_india.geojson"
    } else {
        "state_india.geojson"
    };

    let db = load_geojson(source)?;
    println!("Serializing state database...");

    let buf = rkyv::to_bytes::<rkyv::rancor::Error>(&db)
        .map_err(|e| GeoError::SerializationError(e.to_string()))?;

    fs::write("state_in.db", &buf).map_err(|e| GeoError::WriteError(e.to_string()))?;
    Ok(())
}

fn build_states_simplified_db() -> Result<(), GeoError> {
    let db = load_geojson("states_simplified.geojson")?;
    println!("Serializing simplified state database...");

    let buf = rkyv::to_bytes::<rkyv::rancor::Error>(&db)
        .map_err(|e| GeoError::SerializationError(e.to_string()))?;

    fs::write("state_in.db", &buf).map_err(|e| GeoError::WriteError(e.to_string()))?;
    Ok(())
}
