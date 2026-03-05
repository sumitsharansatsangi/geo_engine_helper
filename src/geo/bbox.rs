pub fn compute_bbox(polygons: &Vec<Vec<(f32,f32)>>) -> [f32;4] {

    let mut min_lon = f32::MAX;
    let mut min_lat = f32::MAX;

    let mut max_lon = f32::MIN;
    let mut max_lat = f32::MIN;

    for ring in polygons {

        for (lon,lat) in ring {

            if *lon < min_lon { min_lon = *lon; }
            if *lat < min_lat { min_lat = *lat; }

            if *lon > max_lon { max_lon = *lon; }
            if *lat > max_lat { max_lat = *lat; }

        }
    }

    [min_lon,min_lat,max_lon,max_lat]
}