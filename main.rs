use std::env;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    //    args[0] e numele programului, restul sunt argumentele noastre.
    let args: Vec<String> = env::args().collect();

    let time_text = get_value(&args, "-s");
    let operation = get_value(&args, "-o");
    let dry_run = args.contains(&"--dry-run".to_string());
    let (time_text, operation) = match (time_text, operation) {
        (Some(t), Some(o)) => (t, o),
        _ => {
            println!("Utilizare: take_a_break -s <durata> -o <operatie> [--dry-run]");
            println!("  durata:  30s, 5m, 1h");
            println!("  operatie: shutdown | reboot | sleep | hibernate");
            return;
        }
    };

    // 3. Transformam durata in secunde.
    let seconds = match parse_duration(&time_text) {
        Some(s) => s,
        None => {
            println!("Durata invalida: {}. Exemple: 30s, 5m, 1h", time_text);
            return;
        }
    };

    // 4. Aflam comanda potrivita pentru sistemul de operare curent.
    let (program, program_args) = match get_command(&operation) {
        Some(cmd) => cmd,
        None => {
            println!("Operatie nesuportata pe acest sistem: {}", operation);
            return;
        }
    };

    println!("Execut '{}' peste {} secunde...", operation, seconds);
    sleep(Duration::from_secs(seconds));

    if dry_run {
        println!("[dry-run] as rula: {} {}", program, program_args.join(" "));
        return;
    }

    let result = Command::new(program).args(&program_args).status();
    if result.is_err() {
        println!("Nu am putut rula comanda: {}", program);
    }
}

// Cauta un flag (ex: "-s") si returneaza valoarea de dupa el.
fn get_value(args: &[String], flag: &str) -> Option<String> {
    let pos = args.iter().position(|a| a == flag)?;
    args.get(pos + 1).cloned()
}

// returneaza numarul de secunde
fn parse_duration(text: &str) -> Option<u64> {
    if let Some(n) = text.strip_suffix('s') {
        return n.parse::<u64>().ok();
    }
    if let Some(n) = text.strip_suffix('m') {
        return n.parse::<u64>().ok().map(|x| x * 60);
    }
    if let Some(n) = text.strip_suffix('h') {
        return n.parse::<u64>().ok().map(|x| x * 3600);
    }
    None
}

// Returneaza (programul, argumentele lui) in functie de OS si operatie.
fn get_command(operation: &str) -> Option<(&'static str, Vec<&'static str>)> {
    if cfg!(target_os = "windows") {
        match operation {
            "shutdown" => Some(("shutdown", vec!["/s", "/t", "0"])),
            "reboot" => Some(("shutdown", vec!["/r", "/t", "0"])),
            "hibernate" => Some(("shutdown", vec!["/h"])),
            "sleep" => Some(("rundll32.exe", vec!["powrprof.dll,SetSuspendState", "0,1,0"])),
            _ => None,
        }
    } else if cfg!(target_os = "linux") {
        match operation {
            "shutdown" => Some(("systemctl", vec!["poweroff"])),
            "reboot" => Some(("systemctl", vec!["reboot"])),
            "hibernate" => Some(("systemctl", vec!["hibernate"])),
            "sleep" => Some(("systemctl", vec!["suspend"])),
            _ => None,
        }
    } else {
        None
    }
}
// cargo run -- -s ?s -o sleep 
// --dry-run test fara sa inchida laptopul