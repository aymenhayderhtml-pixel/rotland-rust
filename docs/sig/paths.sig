paths/src/lib.rs
pub struct RepoNotFoundError { message: String }
pub fn find_repo_root_from(env_override: Option<&Path>, cwd: Option<&Path>, exe: Option<&Path>,) -> Result<PathBuf, RepoNotFoundError> // Pure function to find the repo root given search locations.
pub fn try_repo_root() -> Result<PathBuf, RepoNotFoundError> // Attempts to discover the repo root, returning a `RepoNotFoundError` on failure.
pub fn repo_root() -> PathBuf // The project folder. Order: the ROTLAND_REPO variable, then up from the current folder (cargo runs
pub fn repo_path(relative: &str) -> PathBuf // A file or folder inside the project, e.g. `repo_path("data/items.json")`.
pub fn try_repo_path(relative: &str) -> Result<PathBuf, RepoNotFoundError> // Attempts to resolve a file or folder inside the project without exiting.
