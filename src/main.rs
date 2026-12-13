use std::{env, fs};

use color_eyre::{Result, eyre::eyre};
use jsonc_parser::{ParseOptions, cst::CstRootNode, json};

fn main() -> Result<()> {

    color_eyre::install()?;
    
    let opencode_cfg_path ="/Users/abdulazizzisan/.config/opencode/opencode.jsonc";
    let claude_config_dir_name = env::args()
        .collect::<Vec<_>>()
        .get(1)
        .ok_or_else(|| eyre!("Invalid Usage. Please provide claude config path."))?.clone();
    
    let jsonc = fs::read_to_string(opencode_cfg_path)?;

    let root = CstRootNode::parse(&jsonc, &ParseOptions::default())?;

    let opencode_cfg = root
        .object_value()
        .ok_or_else(|| eyre!("Unable to parse opencode configuration"))?;

    // println!("{}", opencode_cfg.to_string());

    let claude_settings = opencode_cfg
        .object_value_or_create("providers")
        .and_then(|obj| obj.object_value_or_create("claude-agent"))
        .and_then(|obj| obj.object_value_or_create("settings"))
        .ok_or_else(|| eyre!("Unable to get claude settings object"))?;

    let claude_config_dir = claude_settings
        .get("configDir")
        .unwrap_or_else(|| claude_settings.append("configDir", json!("~/.claude")));

    claude_config_dir.set_value(json!(claude_config_dir_name));

    let tmp = format!("{opencode_cfg_path}.tmp");
    fs::write(&tmp, root.to_string())?;
    fs::rename(&tmp, &opencode_cfg_path)?;
    Ok(())
}
