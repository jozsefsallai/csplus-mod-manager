use std::path::Path;

pub fn reveal_in_file_manager(path: &Path) -> Result<(), String> {
    open::that(path).map_err(|e| e.to_string())
}
