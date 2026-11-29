use std::path::PathBuf;

pub fn ui_path() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/ui"))
}

#[cfg(test)]
mod tests {
    use super::*;

    slint::slint! {
        #[edition = "1.19"]
        import { MapView } from "ui/map-view.slint";
        export component MapViewTest inherits Window { MapView {} }
    }

    #[test]
    fn ui_path_contains_the_map_view() {
        assert!(ui_path().join("map-view.slint").is_file());
    }
}
