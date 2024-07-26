use std::fs;
use std::fs::File;
use std::io;

use localhost::config::ServerConfig;

pub fn init_dir(servers: &ServerConfig) -> Result<(), io::Error> {
    // delete_dir_contents()?;

    for server in &servers.servers {
        // let directory = format!("{}", server.host.replace(".", "_"));
        let mut directory = String::new();
        let mut root_dir = String::new();
        let mut sub_dir = String::new();
        server.routes.iter().for_each(|s| {
            if s.path == "/" {
                directory = s.root_directory.clone()
            } else {
                sub_dir = s.path.clone();
                root_dir = s.root_directory.clone();
            }
            let _dir = create_dir(&directory);
            if server.routes.len() > 1 {
                let _sub_dir = create_sub_dir(&root_dir, &sub_dir);
            }
        });
        // println!("Dossier '{}' créé avec succès", directory);
    }

    Ok(())
}

fn create_dir(directory: &str) -> io::Result<()> {
    fs::create_dir_all(format!("./www/{}", directory))?;
    Ok(())
}
fn create_sub_dir(root_directory: &str, directory: &str) -> io::Result<()> {
    // println!("DIR/FILE TO CREATE: ./www/{}{}", root_directory, directory.trim_start_matches('/'));
    match File::create(format!(
        "./www/{}{}",
        root_directory,
        directory.trim_start_matches('/')
    )) {
        Ok(_) => println!("file created......"),
        Err(_) => {
            fs::create_dir_all(format!("./www/{}{}", root_directory, directory))?;
            println!("directory created......");
        }
    }
    Ok(())
}

fn delete_dir_contents() -> io::Result<()> {
    let contents = fs::read_dir("./www/")?;

    for entry in contents {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            fs::remove_dir_all(path)?;
        }
    }

    Ok(())
}
