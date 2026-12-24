use anyhow::{Context, Result};
use std::env;

pub struct AppConfig {
    pub openai_api_key: String,
    pub openai_model: String,
    pub server_host: String,
    pub server_port: String,
    pub data_dir: String,
    pub agent_min_iterations: usize,
    pub agent_max_iterations: usize,
}

//load enviroment variable
pub fn load() -> Result<AppConfig> {
    dotenvy::dotenv().ok();
    let openai_api_key =
        env::var("OPENAI_API_KEY").context("OPENAI_API_KEY is missing from environment")?;
    let openai_model =
        env::var("OPENAI_MODEL").context("OPENAI_MODEL is missing from environment")?;

    //Load Appconfig with required env variable
    Ok(AppConfig {
        openai_api_key,
        openai_model,
        server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
        server_port: env::var("SERVER_PORT").unwrap_or_else(|_| "8080".to_string()),
        data_dir: env::var("DATABASE_URL").unwrap_or_else(|_| "./data".to_string()),
        agent_min_iterations: env::var("AGENT_MIN_ITERATIONS")
            .unwrap_or_else(|_| "8".to_string())
            .parse::<usize>()?,
        agent_max_iterations: env::var("AGENT_MAX_ITERATIONS")
            .unwrap_or_else(|_| "8".to_string())
            .parse::<usize>()?,
    })
}
