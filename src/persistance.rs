use std::fs::{File, OpenOptions};
use std::io::{BufReader};
use std::path::Path;

use crate::storage::Storage;


const STORE_FILE: &str = "store.json";

pub fn load_from_file(storage: &Storage) {
    if !Path::new(STORE_FILE).exists() {
        println!("No Persistance file found, starting fresh");
        return;
    }

    let file = match File::open(STORE_FILE) {
        Ok(file) => file,
        Err(e) => {
            println!("Error opening file: {}", e);
            return;
        }
    };

    let reader = BufReader::new(file);
    let map: Result<std::collections::HashMap<String, String>, _> = serde_json::from_reader(reader);

    match map {
        Ok(data) => {
            for (k, v) in data {
                storage.set(k, v);
            }
            println!("Data loaded from {}", STORE_FILE);
        }
        Err(e) => eprintln!("Failed to deserialize store file: {}", e),
    }
}

pub fn save_to_file(storage: &Storage) {
    let data = storage.snapshot();

    match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(STORE_FILE)
    {
        Ok(mut file) => {
            if let Err(e) = serde_json::to_writer_pretty(&mut file, &data) {
                eprintln!("Failed to write store file: {}", e);
            } else {
                println!("Data saved to {}", STORE_FILE);
            }
        }
        Err(e) => {
            eprintln!("Failed to open store file for writing: {}", e);
        }
    }
}
