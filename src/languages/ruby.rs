use crate::{config::FeludaConfig, licenses::LicenseInfo};
use std::collections::HashMap;
use std::fs;
use crate::licenses::{License, fetch_licenses_from_github};
use std::path::Path;

/// Check if a gemfile sources a gemspec file and return its path if found.
fn find_sourced_gemspec(gemfile_path: &str) -> Option<std::path::PathBuf> {
    let gemfile_dir = Path::new(gemfile_path).parent()?;
    let content = fs::read_to_string(gemfile_path).ok()?;

    // Look for `gemspec` directive in the Gemfile. 
    if content.contains("gemspec") {
        if let Ok(entries) = fs::read_dir(gemfile_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if let Some(ext) = path.extension() {
                    if ext == "gemspec" {
                        return Some(path);
                    }
                }
            }
        }
    }
    None
}

fn parse_gemfile_and_gemspec(
    gemfile_path: &str,
    known_licenses: &HashMap<String, License>
) -> Vec<LicenseInfo> {
    // Check  if the gemfile contains the gemspec directive.
    let gemspec_path = find_sourced_gemspec(gemfile_path);
    let mut licenses = Vec::new();
    if let Some(gemspec) = gemspec_path {
        // Parse the gemspec for dependencies and license info
        licenses.extend(parse_gemspec(gemspec.to_str().unwrap(), known_licenses, config));
    }

    licenses.extend(parse_gemfile_dependencies(gemfile_path, known_licenses, config));
    licenses
}

/// Parse runtime dependencies from a Gemfile.
fn parse_gemfile_dependencies(
    gemfile_path: &str,
    known_licenses: &HashMap<String, License>,
    config: &FeludaConfig,
) -> Vec<LicenseInfo> {
    let mut licenses = Vec::new();
    // TODO: Implement Gemfile parsing
    licenses
}

/// parse dependencies from a .gemspec file
fn parse_gemspec(
    gemspec_path: &str,
    known_licenses: &HashMap<String, License>,
    config: &FeludaConfig,
) -> Vec<LicenseInfo> {
    let mut licenses = Vec::new();
    // TODO: Implement Gemfile parsing
    licenses
}


pub fn analyze_ruby_licenses(project_file_path: &str, config: &FeludaConfig) -> Vec<LicenseInfo> {
    // get known licenses from github
    let known_licenses = match fetch_licenses_from_github() {
        Ok(licenses) => licenses,
        Err(_) => HashMap::new(),
    };

    // Dispatch based on file type
    if project_file_path.ends_with("Gemfile") {
        parse_gemfile_and_gemspec(project_file_path, &known_licenses)
    } else if project_file_path.ends_with(".gemspec") {
        parse_gemspec(project_file_path, &known_licenses, config)
    } else {
        Vec::new()
    }
}

/// Read the output of the https://rubygems.org API to fetch license info for a gem
fn fetch_license_for_ruby_gem(name: &str) -> Option<String> {
    // Query https://rubygems.org/api/v1/gems/{gem_name}.json
    // Extract from "licenses" field
    let url = format!("https://rubygems.org/api/v1/gems/{}.json", name);
    let response = reqwest::blocking::get(&url).ok()?;
    if response.status().is_success() {
        let gem_info: serde_json::Value = response.json().ok()?;
        if let Some(licenses) = gem_info.get("licenses") {
            if let Some(license_array) = licenses.as_array() {
                let license_list: Vec<String> = license_array
                    .iter()
                    .filter_map(|l| l.as_str().map(|s| s.to_string()))
                    .collect();
                return Some(license_list.join(", "));
            }
        }
    }
    None
}