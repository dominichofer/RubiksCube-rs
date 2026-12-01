use rubikscube::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <path_to_pos_file>", args[0]);
        std::process::exit(1);
    }
    let pos_file_path = &args[1];

    let twist_sequences = read_twist_file(pos_file_path);
    assert!(twist_sequences.len() > 0, "No twist sequences found in the file!");

    for twist_sequence in twist_sequences {
        let cube = FaceCube::twists(&twist_sequence);
        println!("{}", cube.string_1d());
    }
}
