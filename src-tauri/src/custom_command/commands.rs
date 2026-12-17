use crate::custom_command::service::run_command;
use crate::error::AppError;
use crate::hotkeys::manager::reload_global_hotkeys;
use crate::settings::service::update_settings_commands;
use common::types::types::CustomCommand;

#[tauri::command]
pub async fn change_settings_commands(
    commands: Vec<CustomCommand>,
) -> Result<Vec<CustomCommand>, AppError> {
    let commands = update_settings_commands(commands).await?;
    reload_global_hotkeys().await;
    Ok(commands)
}

#[tauri::command]
pub async fn run_custom_command(command: CustomCommand) -> Result<String, AppError> {
    run_command(&command).await.map_err(AppError::Message)
}
