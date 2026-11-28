use cm_save::{Abilities, Index, Session};
use std::{error::Error, ffi::OsString, path::Path, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [command, source] if command == "inspect" => {
            let index = Index::open(Path::new(source))?;
            println!("{} blocos em {} bytes", index.blocks().len(), index.length);
            for (name, block) in index.blocks() {
                println!("{:>11} {:>11}  {name}", block.offset, block.size);
            }
        }
        [command, source, query] if command == "roster" => {
            let save = Session::open(Path::new(source))?;
            let query = query.to_string_lossy();
            let clubs = save.clubs(&query, 0, 30);
            let club = if clubs.total == 1 {
                clubs.items.first().copied()
            } else {
                let mut exact = clubs.items.iter().copied().filter(|club| club.name.eq_ignore_ascii_case(&query));
                exact.next().filter(|_| exact.next().is_none())
            };
            let Some(club) = club else {
                for club in clubs.items {
                    println!("{} {}", club.id, club.name);
                }
                return Err("Informe um nome que corresponda a um único clube.".into());
            };
            let roster = save.players("", Some(club.id), 0, usize::MAX);
            println!("{} (#{}): {} jogadores", club.name, club.id, roster.total);
            for player in roster.items {
                println!("{}\t{}\t{}\t{}", player.id, player.name, player.abilities.ca, player.abilities.pa);
            }
        }
        [command, source, id, ca, pa, destination] if command == "export" => {
            let mut save = Session::open(Path::new(source))?;
            let id = id.to_string_lossy().parse()?;
            let before = save.player(id)?.abilities;
            let value = |arg: &OsString, previous| {
                if arg == "-" { Ok(previous) } else { arg.to_string_lossy().parse() }
            };
            save.stage(id, Abilities { ca: value(ca, before.ca)?, pa: value(pa, before.pa)? })?;
            save.export(Path::new(destination))?;
            println!("Cópia exportada em {}", Path::new(destination).display());
        }
        _ => return Err("Uso: cm-save inspect <save> | roster <save> <clube> | export <save> <id> <CA|-> <PA|-> <destino>".into()),
    }
    Ok(())
}
