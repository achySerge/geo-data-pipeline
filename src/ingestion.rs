use geojson::GeoJson;
use std::fs;

#[allow(dead_code)]
pub fn load_geojson(path: &str) -> GeoJson {
    let data = fs::read_to_string(path).expect("Impossible de lire le fichier");
    data.parse::<GeoJson>().expect("Erreur parsing GeoJSON")
}
