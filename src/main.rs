use rand::seq::SliceRandom;
use std::path::PathBuf;
use std::{env::current_dir, time::SystemTime};
use std::{fs, vec};
use tabled::settings::object::{Cell, Columns, Rows};
use tabled::settings::{Color, Remove, Style};
use tabled::{Table, Tabled};

use chrono::{DateTime, Utc};
use clap::{Parser, Subcommand, command};
use serde::{Deserialize, Serialize};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Turn debugging information on
    #[arg(short, long, action = clap::ArgAction::Count)]
    debug: u8,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Resets selection
    Reset {
        /// lists test values
        #[arg(short, long)]
        number: usize,

        /// specify category to practice
        #[arg(short, long)]
        category: Option<String>,
    },

    /// Reveals answers
    Flip {
        /// Reveals answers at specific indices
        #[arg(short, long)]
        index: Option<usize>,

        /// Reveals next unflipped
        #[arg(short, long)]
        next: bool,

        /// Reveals next unflipped
        #[arg(short, long)]
        all: bool,
    },

    /// Removes entries
    Remove {
        /// Removes entry with specific id
        #[arg(short, long)]
        force: usize,
    },

    /// Add entries
    Add {
        /// Category name
        #[arg(short, long)]
        category: String,

        /// Prompt text
        #[arg(short, long)]
        prompt: String,

        /// Answer text
        #[arg(short, long)]
        answer: String,
    },

    /// List entries
    List {
        /// Category name
        #[arg(short, long)]
        category: Option<String>,
    },

    /// Modify entry
    Modify {
        /// Category name
        #[arg(short, long)]
        index: usize,

        /// Category name
        #[arg(short, long)]
        category: Option<String>,

        /// Prompt text
        #[arg(short, long)]
        prompt: Option<String>,

        /// Answer text
        #[arg(short, long)]
        answer: Option<String>,
    },
}

#[derive(Serialize, Deserialize, Clone, Tabled)]
struct Entry {
    id: usize,
    category: String,
    prompt: String,
    answer: String,
    date_added: String,
    date_modified: String,
}

impl Entry {
    fn new(id: usize, category: String, prompt: String, answer: String) -> Self {
        let now: DateTime<Utc> = SystemTime::now().into();
        let now_str = now.format("%a, %b %e %Y");

        Self {
            id: id,
            category: category,
            prompt: prompt,
            answer: answer,
            date_added: format!("{}", now_str),
            date_modified: format!("{}", now_str),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct ActiveEntry {
    entry: Entry,
    reveal: bool,
}

impl ActiveEntry {
    fn new(entry: &Entry) -> Self {
        ActiveEntry {
            entry: entry.clone(),
            reveal: false,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Store {
    session: Vec<ActiveEntry>,
    entries: Vec<Entry>,
}

impl Store {
    fn new() -> Self {
        Self {
            session: vec![],
            entries: vec![],
        }
    }
}

fn main() {
    let cli = Cli::parse();

    // Check for "factoid.json file in current directory"
    let curr_dir = current_dir().expect("Unable to access current directory.");
    let factoid_file = curr_dir.join("factoid.json");

    if !fs::exists(&factoid_file).expect("Unable to check for root file.") {
        println!("Root file not found, creating ...");
        let new_store = Store::new();
        let new_store_str = serde_json::to_string(&new_store).expect("Serialise fail.");
        fs::write(&factoid_file, new_store_str).expect("Could not create root file.");
    }

    let contents = fs::read_to_string(&factoid_file).expect("Unable to read root file");
    let mut store: Store = serde_json::from_str(contents.as_str()).expect("Parse fail.");

    // You can see how many times a particular flag or argument occurred
    // Note, only flags can have multiple occurrences
    match cli.debug {
        0 => {}
        1 => println!("Debug mode is kind of on"),
        2 => println!("Debug mode is on"),
        _ => println!("Don't be crazy"),
    }

    if let Some(cmd) = cli.command {
        print!("{}[2J", 27 as char);

        match cmd {
            Commands::Add {
                category,
                prompt,
                answer,
            } => {
                let n = store.entries.len();
                let next_idx = next_idx(&store.entries);
                let new_entry = Entry::new(next_idx, category.clone(), prompt, answer);

                store.entries = [
                    store.entries[0..next_idx].to_vec(),
                    vec![new_entry],
                    store.entries[next_idx..n].to_vec(),
                ]
                .concat();

                show_store(&store.entries, &category);
            }

            Commands::Flip { index, all, next } => {
                if let Some(i) = index {
                    store.session.iter_mut().for_each(|sesh| {
                        if i == sesh.entry.id {
                            sesh.reveal = !sesh.reveal;
                        }
                    });
                } else if all {
                    let new_flag = !store.session.iter().all(|s| s.reveal);
                    store
                        .session
                        .iter_mut()
                        .for_each(|sesh| sesh.reveal = new_flag);
                } else if next && let Some(e) = store.session.iter_mut().find(|sesh| !sesh.reveal) {
                    e.reveal = true;
                }

                show_session(&store.session);
            }

            Commands::List { category } => {
                let cat = category.unwrap_or("".to_string());
                show_store(&store.entries, &cat);
            }

            Commands::Remove { force } => {
                store.entries = store
                    .entries
                    .iter()
                    .filter(|e| e.id != force)
                    .map(|e| e.to_owned())
                    .collect();

                store.session = store
                    .session
                    .iter()
                    .filter(|e| e.entry.id != force)
                    .map(|e| e.to_owned())
                    .collect();

                show_session(&store.session);
            }

            Commands::Reset { number, category } => {
                let cat = category.unwrap_or("".to_string());
                let entries = store
                    .entries
                    .iter()
                    .filter(|entry| entry.category.starts_with(&cat))
                    .map(|entry| entry.to_owned())
                    .collect();

                let idxs = random_n(&entries, number);
                let active = store.entries.iter().filter_map(|entry| {
                    if idxs.contains(&entry.id) {
                        Some(ActiveEntry::new(entry))
                    } else {
                        None
                    }
                });
                store.session = active.collect();
                show_session(&store.session);
            }

            Commands::Modify {
                index,
                category,
                prompt,
                answer,
            } => {
                if let Some(entry) = store.entries.iter_mut().find(|e| e.id == index) {
                    if let Some(cat) = category {
                        entry.category = cat;
                    }
                    if let Some(pmp) = prompt {
                        entry.prompt = pmp;
                    }
                    if let Some(ans) = answer {
                        entry.answer = ans;
                    }
                }

                if let Some(entry) = store.entries.iter().find(|e| e.id == index) {
                    show_store(&store.entries, &entry.category);
                }
            }
        }

        write_store(factoid_file, &store);
    } else {
        show_session(&store.session);
    }
}

fn show_store(session: &Vec<Entry>, prefix: &str) {
    let session = session
        .iter()
        .filter(|e| e.category.starts_with(prefix))
        .map(|e| e.to_owned());

    let mut table = Table::new(session);

    table.with(Style::rounded());
    table.modify(Columns::first(), Color::FG_BRIGHT_GREEN);
    table.modify(Rows::first(), Color::BOLD);

    println!("{}", table);
}

fn show_session(session: &Vec<ActiveEntry>) {
    let mut table = Table::new(session.iter().map(|e| e.entry.clone()));
    table.with(Style::rounded());
    table.with(Remove::column(Columns::one(1)));
    table.with(Remove::column(Columns::one(4)));
    table.with(Remove::column(Columns::one(3)));

    table.modify(Columns::first(), Color::FG_BRIGHT_MAGENTA);
    table.modify(Rows::first(), Color::BOLD);

    for i in 0..table.count_rows() - 1 {
        if !session[i].reveal {
            table.modify(Cell::new(i + 1, 2), "-----");
        }
    }

    println!("{}", table);
}

fn next_idx(entries: &Vec<Entry>) -> usize {
    let n = entries.len();
    for i in 0..n {
        if i != entries[i].id {
            return i;
        }
    }
    return n;
}

fn write_store(file_name: PathBuf, store: &Store) {
    let out_str = serde_json::to_string(&store).expect("Stringify failure.");
    fs::write(file_name, out_str).expect("Write failure.");
}

fn random_n(entries: &Vec<Entry>, count: usize) -> Vec<usize> {
    let mut numbers: Vec<usize> = entries.iter().map(|e| e.id).collect();
    numbers.shuffle(&mut rand::rng());
    return numbers[0..count].to_vec();
}
