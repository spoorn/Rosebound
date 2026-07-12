/// Finds `assets` in the working directory or either of its first two parents
///
/// A missing directory is a startup error because the client cannot present required content
pub fn asset_path() -> String {
    let working_directory =
        std::env::current_dir().expect("failed to determine the current working directory");
    let candidates = working_directory
        .ancestors()
        .take(3)
        .map(|directory| directory.join("assets"))
        .collect::<Vec<_>>();
    let attempted_paths = candidates
        .iter()
        .map(|candidate| candidate.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");

    candidates
        .into_iter()
        .find(|candidate| candidate.join(".asset-root").is_file())
        .unwrap_or_else(|| panic!("runtime assets directory not found; checked: {attempted_paths}"))
        .to_string_lossy()
        .into_owned()
}
