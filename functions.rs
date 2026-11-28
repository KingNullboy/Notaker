use std::fs;
use EasyRust::*;

pub fn getcontents() -> serde_json::Value {
	serde_json::from_str(&fs::read_to_string(format!("{}/notaker.json", std::env::var("HOME").unwrap())).unwrap_or_else(|_| "{}".to_string())).unwrap()
}

pub fn gettitleordesc(contents: &serde_json::Value, act: i64, titleordesc: String, usenano: bool, newnote: bool) -> String {
	if !["title", "desc"].contains(&titleordesc.as_str()) {
		panic!("That's not how you use this function you doofus") // I'm probably going to get called a doofus soon
	}
	if usenano {
		if !newnote {
			let selentry = contents.as_object().unwrap().iter().nth((act-1) as usize).unwrap();
			fs::write("/tmp/notaker-note.txt", format!("{}", if titleordesc == "title" { selentry.0.to_string() } else { selentry.1.as_str().unwrap_or("").to_string() })).unwrap();
		}
		inputs(&format!("Edit the note {}. (press Enter to continue)", if titleordesc == "title" { "title" } else { "desc" })).unwrap();
		std::process::Command::new("nano").arg("/tmp/notaker-note.txt").status().expect("Failed to launch nano");
		fs::read_to_string("/tmp/notaker-note.txt").unwrap_or_else(|_| format!("Note {}", if titleordesc == "title" { "title" } else { "description" }))
	} else {
		inputs(&format!("What do you want the {} to be?\n> ", if titleordesc == "title" { "title" } else { "description" })).unwrap()
	}
}

pub fn save(contents: &serde_json::Value) {
	match fs::write(format!("{}/notaker.json", std::env::var("HOME").unwrap()), serde_json::to_string(&contents).unwrap()) {
		Ok(value) => value, // do nothing lol
		Err(_) => println!("Failed to save to ~/notaker.json.")
	};
}