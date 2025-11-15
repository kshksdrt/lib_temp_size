use napi::{Error, Result, Status};
use napi_derive::napi;
use std::env;

#[napi]
pub async fn get_temp_dir_size() -> Result<f64> {
    // This seems to get the path reliably on Windows, macOS, and Linux automatically.
    let path_clone = env::temp_dir();
    let temp_dir_path = path_clone.clone();

    // This prevents blocking the Node.js event loop, and the user receives a JS Promise
    let size_result =
        tokio::task::spawn_blocking(move || fs_extra::dir::get_size(temp_dir_path)).await;

    match size_result {
        Ok(Ok(size)) => Ok(size as f64),
        Ok(Err(fs_err)) => {
            // Maybe because the directory is locked or permission.
            let err_msg = format!("Failed to calculate size: {}", fs_err);
            // TODO: Improve error message, when a new cause of failure is discovered.
            Err(Error::new(Status::GenericFailure, err_msg))
        }
        Err(join_err) => {
            let err_msg = format!("Task failed to execute: {}", join_err);
            Err(Error::new(Status::GenericFailure, err_msg))
        }
    }
}
