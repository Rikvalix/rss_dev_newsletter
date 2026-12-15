use crate::domain::ai::ai_file_properties_loader::FileType::{JsonSchema, Prompt};
use crate::utils::path_utils::get_current_exec_path;
use std::{fs, io};

pub struct AiFilePropertiesLoader {}

impl AiFilePropertiesLoader {
    pub fn load_prompt(file_path: &str) -> io::Result<String> {
        fs::read_to_string(get_ai_directory(file_path, Prompt)?)
    }
    pub fn load_json_schema(file_path: &str) -> io::Result<String> {
        fs::read_to_string(get_ai_directory(file_path, JsonSchema)?)
    }
}

fn get_ai_directory(file_path: &str, file_type: FileType) -> io::Result<String> {
    let directory = match file_type {
        Prompt => "prompt",
        JsonSchema => "json_schema",
    };
    Ok(format!(
        "{}/config/ai/{}/{}",
        get_current_exec_path()?.to_string_lossy(),
        directory,
        file_path
    ))
}

enum FileType {
    Prompt,
    JsonSchema,
}
