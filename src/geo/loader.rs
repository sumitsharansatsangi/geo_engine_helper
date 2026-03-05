use serde_json::Value;
use std::fs;

use super::bbox::compute_bbox;
use super::error::GeoError;
use super::model::{Country, GeoDB};

pub fn load_geojson(path: &str) -> Result<GeoDB, GeoError> {
    println!("Loading GeoJSON: {}", path);

    let data = fs::read_to_string(path).map_err(|e| GeoError::FileReadError(e.to_string()))?;

    let json: Value =
        serde_json::from_str(&data).map_err(|e| GeoError::JsonParseError(e.to_string()))?;

    let features = json["features"]
        .as_array()
        .ok_or(GeoError::MissingFeatures)?;

    let mut countries = Vec::new();
    let mut skipped = 0usize;

    for feature in features {
        let props = &feature["properties"];

        let name = parse_name(props);

        let Some(iso2) = parse_iso2(props, &name) else {
            eprintln!("Skipping feature with invalid ISO code: {}", name);
            skipped += 1;
            continue;
        };

        let Some(geom) = feature.get("geometry").filter(|g| !g.is_null()) else {
            eprintln!("Skipping feature with missing geometry: {}", name);
            skipped += 1;
            continue;
        };

        let Some(geom_type) = geom["type"].as_str() else {
            eprintln!("Skipping feature with invalid geometry type: {}", name);
            skipped += 1;
            continue;
        };

        let Some(coords) = geom["coordinates"].as_array() else {
            eprintln!("Skipping feature with missing coordinates: {}", name);
            skipped += 1;
            continue;
        };

        let mut polygons = Vec::new();

        match geom_type {
            "Polygon" => {
                for ring in coords {
                    let mut points = Vec::new();

                    for pt in ring.as_array().ok_or(GeoError::MissingCoordinates)? {
                        let lon = pt[0].as_f64().ok_or(GeoError::MissingCoordinates)? as f32;

                        let lat = pt[1].as_f64().ok_or(GeoError::MissingCoordinates)? as f32;

                        points.push((lon, lat));
                    }

                    polygons.push(points);
                }
            }

            "MultiPolygon" => {
                for poly in coords {
                    for ring in poly.as_array().ok_or(GeoError::MissingCoordinates)? {
                        let mut points = Vec::new();

                        for pt in ring.as_array().ok_or(GeoError::MissingCoordinates)? {
                            let lon = pt[0].as_f64().ok_or(GeoError::MissingCoordinates)? as f32;

                            let lat = pt[1].as_f64().ok_or(GeoError::MissingCoordinates)? as f32;

                            points.push((lon, lat));
                        }

                        polygons.push(points);
                    }
                }
            }

            _ => return Err(GeoError::InvalidGeometry),
        }

        let bbox = compute_bbox(&polygons);

        countries.push(Country {
            name,
            iso2,
            bbox,
            polygons,
        });
    }

    println!("Loaded {} countries", countries.len());
    if skipped > 0 {
        println!("Skipped {} unsupported entries", skipped);
    }

    Ok(GeoDB { countries })
}

fn parse_name(props: &Value) -> String {
    props["name"]
        .as_str()
        .or_else(|| props["st_nm"].as_str())
        .unwrap_or("Unknown")
        .to_string()
}

fn parse_iso2(props: &Value, name: &str) -> Option<[u8; 2]> {
    if let Some(iso2) = props["ISO3166-1-Alpha-2"].as_str() {
        let upper = iso2.to_ascii_uppercase();
        let bytes = upper.as_bytes();

        if bytes.len() == 2 && bytes.iter().all(|b| b.is_ascii_alphabetic()) {
            return Some([bytes[0], bytes[1]]);
        }

        if upper == "CN-TW" {
            return Some(*b"TW");
        }
    }

    if let Some(state_code) = props["state_code"].as_u64() {
        let code = format!("{:02}", state_code % 100);
        let b = code.as_bytes();
        return Some([b[0], b[1]]);
    }

    let letters: Vec<u8> = name
        .bytes()
        .filter(|b| b.is_ascii_alphabetic())
        .map(|b| b.to_ascii_uppercase())
        .collect();

    if letters.len() >= 2 {
        return Some([letters[0], letters[1]]);
    }

    None
}
