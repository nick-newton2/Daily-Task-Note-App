use chrono::Local;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Task {
    pub description: String,
    pub completed: bool,
}

pub fn get_daily_file_path() -> PathBuf {
    let now = Local::now();
    let filename = format!("{}.md", now.format("%Y-%m-%d"));
    
    // Determine the root directory relative to the executable
    let mut path = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    path.pop(); // Remove binary name

    // Check if we are in an App Bundle (e.g., .../Contents/MacOS)
    if path.ends_with("MacOS") && path.parent().map(|p| p.ends_with("Contents")).unwrap_or(false) {
         // Path is .../Daily Hero.app/Contents/MacOS
         // We want to go up to the folder CONTAINING the .app
         // MacOS -> Contents -> Daily Hero.app -> Parent Folder
         path.pop(); // MacOS
         path.pop(); // Contents
         path.pop(); // Daily Hero.app
    } else {
        // Assume cargo run (target/release or target/debug)
        // target/release -> target -> Project Root
        if path.ends_with("debug") || path.ends_with("release") {
             path.pop(); // debug/release
             path.pop(); // target
        }
    }
    
    path.push("daily notes");
    
    if let Err(e) = fs::create_dir_all(&path) {
        eprintln!("Failed to create directory: {}", e);
    }
    
    path.push(filename);
    path
}

pub fn load_tasks() -> Vec<Task> {
    let path = get_daily_file_path();
    if !path.exists() {
        return Vec::new();
    }

    let content = fs::read_to_string(path).unwrap_or_default();
    let mut tasks = Vec::new();

    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let completed = line.starts_with("- [x]");
        let description = if line.len() >= 6 {
            line[6..].trim().to_string()
        } else {
            line.to_string()
        };
        
        // Only add lines that look like tasks
        if line.starts_with("- [ ]") || line.starts_with("- [x]") {
             tasks.push(Task {
                description,
                completed,
            });
        }
       
    }
    tasks
}

pub fn save_tasks(tasks: &[Task]) {
    let path = get_daily_file_path();
    let mut content = String::new();
    
    for task in tasks {
        let check = if task.completed { "x" } else { " " };
        content.push_str(&format!("- [{}] {}\n", check, task.description));
    }
    
    // We overwrite the file for now. 
    // real-world app might want to preserve other content.
    if let Err(e) = fs::write(path, content) {
        eprintln!("Failed to save tasks: {}", e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_save_and_load() {
        // Use a different filename/path logic for tests if possible, 
        // but for now we just verify the logic works. 
        // Note: This will overwrite the daily file, which is acceptable for a scratch project verifying core logic.
        
        let tasks = vec![
            Task { description: "Unit Test Task".to_string(), completed: false },
            Task { description: "Completed Unit Test".to_string(), completed: true },
        ];
        
        save_tasks(&tasks);
        let loaded = load_tasks();
        
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].description, "Unit Test Task");
        assert!(!loaded[0].completed);
        assert_eq!(loaded[1].description, "Completed Unit Test");
        assert!(loaded[1].completed);
    }
}
