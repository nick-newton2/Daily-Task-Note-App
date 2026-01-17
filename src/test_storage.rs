mod storage;

use storage::{Task, save_tasks, load_tasks};

fn main() {
    println!("Testing storage logic...");
    
    // Create some dummy tasks
    let tasks = vec![
        Task { description: "Test Task 1".to_string(), completed: false },
        Task { description: "Test Task 2".to_string(), completed: true },
    ];
    
    // Save them
    println!("Saving tasks...");
    save_tasks(&tasks);
    
    // Load them back
    println!("Loading tasks...");
    let loaded_tasks = load_tasks();
    
    // Verify
    assert_eq!(loaded_tasks.len(), 2);
    assert_eq!(loaded_tasks[0].description, "Test Task 1");
    assert_eq!(loaded_tasks[0].completed, false);
    assert_eq!(loaded_tasks[1].description, "Test Task 2");
    assert_eq!(loaded_tasks[1].completed, true);
    
    println!("Storage verification passed! File created at: {:?}", storage::get_daily_file_path());
}
