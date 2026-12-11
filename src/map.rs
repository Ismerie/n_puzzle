use std::fs;
use std::process::Command;

pub fn generate_map(size: usize) -> Result<String, String> {
    let output = Command::new("python3")
        .arg("npuzzle-gen.py")
        .arg(size.to_string())
        .output()
        .map_err(|err| format!("Impossible d'executer python3 npuzzle-gen.py : {}", err))?;

    if !output.status.success() {
        return Err(format!(
            "npuzzle-gen.py a echoue (code {:?}) : {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    String::from_utf8(output.stdout)
        .map_err(|err| format!("Sortie non UTF-8 de npuzzle-gen.py : {}", err))
}

pub fn read_map(path: String) -> Result<String, String> {
    fs::read_to_string(path.clone())
        .map_err(|err| format!("Impossible de lire le fichier '{}' : {}", path, err))
}
