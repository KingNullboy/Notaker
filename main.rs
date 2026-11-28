use std::fs;
use EasyRust::*;
mod functions;
use functions::*;

fn main() {
	let args: Vec<String> = std::env::args().collect();

	if args.len() <= 1 || args[1] == "tui" || args[1] == "tooey" {
		// tooey
		println!("KingNullboy's Notaker");
		loop {
			for (i,opt) in vec!["Create/Edit", "Read", "Delete", "Exit"].iter().enumerate() {
				println!("{}. {}", i+1, opt);
			}
			let act= match inputi("What do you want to do?\n> ") {
				Ok(value) => value,
				Err(_) => {
					println!("That's not an option.");
					continue;
				}
			};

			match act {
				1 => {
					let mut contents: serde_json::Value = getcontents();
					loop {
						let contlen = contents.as_object().unwrap().len() as i64;
						for (i,opt) in contents.as_object().unwrap().iter().enumerate() {
							println!("{}. {}", i+1, opt.0.as_str().trim());
						}
						println!("{}. New", contents.as_object().unwrap().len()+1);
						println!("{}. Exit", contents.as_object().unwrap().len()+2);
						let act: i64 = match inputi("Which note do you want to edit?\n> ") {
							Ok(value) => value,
							Err(_) => {
								println!("That's not an option.");
								continue;
							}
						};
						fs::File::create("/tmp/notaker-note.txt").unwrap();
						if act >= 1 && act < contlen+1 {
							let title = gettitleordesc(&contents, act, "title".to_string(), true, false);
							let desc = gettitleordesc(&contents, act, "desc".to_string(), true, false);

							let key = contents.as_object().unwrap().iter().nth((act-1) as usize).unwrap().0.clone();
							contents.as_object_mut().unwrap().remove(&key).unwrap();
							contents.as_object_mut().unwrap().insert(title, serde_json::Value::String(desc));
							save(&contents);
						} else if act == contlen+1 {
							let title = gettitleordesc(&contents, act, "title".to_string(), false, true);
							let desc = gettitleordesc(&contents, act, "desc".to_string(), true, true);

							contents.as_object_mut().unwrap().insert(title, serde_json::Value::String(desc));
							save(&contents);
						} else if act == contlen+2 {
							break;
						} else {
							println!("That's not an option.");
							continue;
						}
					}
				},
				2 => {
					let contents: serde_json::Value = getcontents();
					loop {
						let contlen = contents.as_object().unwrap().len() as i64;
						for (i,opt) in contents.as_object().unwrap().iter().enumerate() {
							println!("{}. {}", i+1, opt.0.as_str().trim());
						}
						println!("{}. Exit", contlen+1);
						let act: i64 = match inputi("Which note do you want to read?\n> ") {
							Ok(value) => value,
							Err(_) => {
								println!("That's not an option.");
								continue;
							}
						};

						if act >= 1 && act < contlen+1 {
							let selentry = contents.as_object().unwrap().iter().nth((act-1) as usize).unwrap();
							println!("Title: {}", selentry.0.as_str().trim());
							println!("Description:\n{}", selentry.1.as_str().unwrap().trim());
						} else if act == contlen+1 {
							break;
						} else {
							println!("That's not an option.");
							continue;
						}
					}
				},
				3 => {
					let mut contents: serde_json::Value = getcontents();
					loop {
						let contlen = contents.as_object().unwrap().len() as i64;
						for (i,opt) in contents.as_object().unwrap().iter().enumerate() {
							println!("{}. {}", i+1, opt.0.as_str().trim());
						}
						println!("{}. Exit", contlen+1);
						let act: i64 = match inputi("Which note do you want to delete?\n> ") {
							Ok(value) => value,
							Err(_) => {
								println!("That's not an option.");
								continue;
							}
						};

						if act >= 1 && act < contlen+1 {
							loop {
								let sure = inputs(&format!("Are you sure you want to delete note \"{}\"?", contents.as_object().unwrap().iter().nth((act-1) as usize).unwrap().0.as_str().trim())).unwrap();
								if sure.to_lowercase().starts_with("y") {
									let key = contents.as_object().unwrap().iter().nth((act-1) as usize).unwrap().0.clone();
									contents.as_object_mut().unwrap().remove(&key).unwrap();
									save(&contents);
									break;
								} else if sure.to_lowercase().starts_with("n") {
									break;
								} else {
									println!("That's not an option.");
								}
							}
						} else if act == contlen+1 {
							break;
						} else {
							println!("That's not an option.");
							continue;
						}
					}
				},
				4 => break,
				64 => println!("I now pronounce you a cool person for knowing my favorite number."), // i'll implement this Soon(tm)
				_ => {
					println!("That's not an option.")
				}
			}
		}
	} else if args[1] == "gui" || args[1] == "gooey" {
		// gooey
		println!("No. Never. Please. Shoot, this is probable. Darn you");
	}
}