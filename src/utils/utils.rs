use std::fs;
use std::io;

use localhost::config::ServerConfig;

pub fn init_dir(servers: &ServerConfig) -> Result<(), io::Error> {
    // delete_dir_contents()?;

    for server in &servers.servers {
        let directory = format!("{}", server.host.replace(".", "_"));
        create_dir(&directory)?;
        // println!("Dossier '{}' créé avec succès", directory);
    }

    Ok(())
}

fn create_dir(directory: &str) -> io::Result<()> {
    fs::create_dir_all(format!("./www/{}", directory))?;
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
