use std::process::Command;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct BrewPackage {
    pub name: String,
    pub version: String,
    pub description: String,
    pub homepage: String,
    pub is_cask: bool,
    pub is_installed: bool,
    pub category: Option<String>,
}

#[derive(Deserialize)]
struct BrewInfoResponse {
    formulae: Vec<FormulaInfo>,
    casks: Vec<CaskInfo>,
}

#[derive(Deserialize)]
struct FormulaInfo {
    name: String,
    desc: Option<String>,
    homepage: Option<String>,
    versions: FormulaVersions,
    installed: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct FormulaVersions {
    stable: Option<String>,
}

#[derive(Deserialize)]
struct CaskInfo {
    token: String,
    desc: Option<String>,
    homepage: Option<String>,
    version: Option<String>,
    installed: Option<serde_json::Value>,
}

pub fn load_installed_packages() -> Result<Vec<BrewPackage>, String> {
    let output = Command::new("brew")
        .args(["info", "--json=v2", "--installed"])
        .output()
        .map_err(|e| format!("Failed to execute 'brew info': {}", e))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }

    let response: BrewInfoResponse = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Failed to parse JSON output: {}", e))?;

    let mut packages = Vec::new();

    for f in response.formulae {
        let version = f.versions.stable.unwrap_or_else(|| "unknown".to_string());
        packages.push(BrewPackage {
            name: f.name,
            version,
            description: f.desc.unwrap_or_default(),
            homepage: f.homepage.unwrap_or_default(),
            is_cask: false,
            is_installed: !f.installed.is_empty(),
            category: None,
        });
    }

    for c in response.casks {
        let version = c.version.unwrap_or_else(|| "unknown".to_string());
        packages.push(BrewPackage {
            name: c.token,
            version,
            description: c.desc.unwrap_or_default(),
            homepage: c.homepage.unwrap_or_default(),
            is_cask: true,
            is_installed: c.installed.is_some() && !c.installed.unwrap().is_null(),
            category: None,
        });
    }

    // Sort alphabetically
    packages.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));

    Ok(packages)
}

pub fn search_package(query: &str) -> Result<Vec<BrewPackage>, String> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }

    let output = Command::new("brew")
        .args(["info", "--json=v2", query])
        .output()
        .map_err(|e| format!("Failed to execute 'brew info': {}", e))?;

    // Note: if query finds nothing, brew returns exit code 1. We should handle it gracefully.
    if !output.status.success() {
        return Ok(Vec::new());
    }

    let response: BrewInfoResponse = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Failed to parse JSON output: {}", e))?;

    let mut packages = Vec::new();

    for f in response.formulae {
        let version = f.versions.stable.unwrap_or_else(|| "unknown".to_string());
        packages.push(BrewPackage {
            name: f.name,
            version,
            description: f.desc.unwrap_or_default(),
            homepage: f.homepage.unwrap_or_default(),
            is_cask: false,
            is_installed: !f.installed.is_empty(),
            category: None,
        });
    }

    for c in response.casks {
        let version = c.version.unwrap_or_else(|| "unknown".to_string());
        packages.push(BrewPackage {
            name: c.token,
            version,
            description: c.desc.unwrap_or_default(),
            homepage: c.homepage.unwrap_or_default(),
            is_cask: true,
            is_installed: c.installed.is_some() && !c.installed.unwrap().is_null(),
            category: None,
        });
    }

    Ok(packages)
}

pub fn get_recommendations(installed: &[BrewPackage]) -> Vec<BrewPackage> {
    let mut recs = vec![
        // Search & Text
        BrewPackage {
            name: "ripgrep".to_string(),
            version: "latest".to_string(),
            description: "Ultra-fast line-oriented search tool (modern alternative to grep)".to_string(),
            homepage: "https://github.com/BurntSushi/ripgrep".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("Search & Text".to_string()),
        },
        BrewPackage {
            name: "fzf".to_string(),
            version: "latest".to_string(),
            description: "General-purpose command-line fuzzy finder".to_string(),
            homepage: "https://github.com/junegunn/fzf".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("Search & Text".to_string()),
        },
        BrewPackage {
            name: "jq".to_string(),
            version: "latest".to_string(),
            description: "Lightweight and flexible command-line JSON processor".to_string(),
            homepage: "https://jqlang.github.io/jq/".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("Search & Text".to_string()),
        },
        // Shell Utilities
        BrewPackage {
            name: "bat".to_string(),
            version: "latest".to_string(),
            description: "A cat clone with syntax highlighting and Git integration".to_string(),
            homepage: "https://github.com/sharkdp/bat".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("Shell Utilities".to_string()),
        },
        BrewPackage {
            name: "eza".to_string(),
            version: "latest".to_string(),
            description: "Modern, feature-rich replacement for ls (written in Rust)".to_string(),
            homepage: "https://eza.rocks/".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("Shell Utilities".to_string()),
        },
        BrewPackage {
            name: "htop".to_string(),
            version: "latest".to_string(),
            description: "Improved interactive process viewer (alternative to top)".to_string(),
            homepage: "https://htop.dev/".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("Shell Utilities".to_string()),
        },
        // Developer tools
        BrewPackage {
            name: "git".to_string(),
            version: "latest".to_string(),
            description: "Distributed revision control system".to_string(),
            homepage: "https://git-scm.com/".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("Developer Tools".to_string()),
        },
        BrewPackage {
            name: "gh".to_string(),
            version: "latest".to_string(),
            description: "GitHub command-line tool".to_string(),
            homepage: "https://cli.github.com/".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("Developer Tools".to_string()),
        },
        BrewPackage {
            name: "neovim".to_string(),
            version: "latest".to_string(),
            description: "Vim-fork focused on extensibility and usability".to_string(),
            homepage: "https://neovim.io/".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("Developer Tools".to_string()),
        },
        // System / Productivity
        BrewPackage {
            name: "tmux".to_string(),
            version: "latest".to_string(),
            description: "Terminal multiplexer (multiple shell windows in one terminal)".to_string(),
            homepage: "https://tmux.github.io/".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("System & Productivity".to_string()),
        },
        BrewPackage {
            name: "tldr".to_string(),
            version: "latest".to_string(),
            description: "Simplified and community-driven man pages".to_string(),
            homepage: "https://tldr.sh/".to_string(),
            is_cask: false,
            is_installed: false,
            category: Some("System & Productivity".to_string()),
        },
    ];

    // Determine installed status dynamically
    for rec in &mut recs {
        rec.is_installed = installed.iter().any(|pkg| pkg.name == rec.name);
    }

    recs
}
