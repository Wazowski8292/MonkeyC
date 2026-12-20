use std::fs::{self, File};
use std::io::prelude::*;
use std::path::Path;
use std::process::Command;

pub fn write_asm(file_name: &str, code: &Vec<String>) {
    let mut file = File::create(file_name).expect("Failed to create file");
    for line in code {
        file.write_all(line.as_bytes()).expect("Failed to write to file");
        file.write_all(b"\n").expect("Failed to write to file");
    }
}

pub fn assemble_and_link(asm_files: &[String], bin_path: &str, specified_link: Option<Vec<String>>) -> bool {
    let mut obj_paths: Vec<String> = Vec::with_capacity(asm_files.len());

    for asm_path in asm_files {
        let obj_path = Path::new(asm_path).with_extension("o").to_string_lossy().into_owned();
        let nasm_status =
            Command::new("nasm").args(["-f", "elf64", asm_path, "-o", &obj_path]).status().expect("Failed to run nasm — is it installed?");
        if !nasm_status.success() {
            eprintln!("nasm failed on {} with exit code: {}", asm_path, nasm_status);
            return false;
        }
        obj_paths.push(obj_path);
    }

    if let Some(links) = specified_link {
        for link in links {
            obj_paths.push(link);
        }
    }

    let mut link_cmd = Command::new("gcc");
    link_cmd.args(&obj_paths).args(["-no-pie", "-o", bin_path]);
    let link_status = link_cmd.status().expect("Failed to run gcc — is it installed?");
    if !link_status.success() {
        eprintln!("gcc failed with exit code: {}", link_status);
        return false;
    }

    println!("Done! Binary Compiled to: {}", bin_path);
    true
}

pub fn delete_asm_files(asm_files: &[String]) {
    for asm_path in asm_files {
        if let Err(err) = fs::remove_file(asm_path) {
            eprintln!("Failed to remove {}: {}", asm_path, err);
        }
    }
}
