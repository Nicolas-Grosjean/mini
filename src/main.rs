use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Debug)]
enum ExitCode {
    // EcSuccess = 0,
    EcErrors = 1,
    EcImpossible = 2,
}
// error list :
// file, line number, error type + id?
/// SmpNewFile : Just open a new file,
///              GOOD : CRAB 1 --> SmpBlank
///              NEUTRAL : blank and comment
/// SmpBlank   : Looking for next record
///              GOOD : BEGIN DEVICE "<string>" --> SmpBegin
///              GOOD : END EXPORT --> SmpFileEnd
///              WARNING : EOF --> ***TODO***
///              NEUTRAL : blank and comment
/// SmpBegin   : *** TEMPORARY JUTS LOOKING FOR END DEVICE ***
///              GOOD : COMMON ***JUST LOOKING FOR END DEVICE*** -> SmpBlank
///              NEUTRAL : blank and comment
/// SmpFileEnd : Looking for end of file
enum StateMachineParser {
    SmpNewFile,
    SmpBlank,
    SmpBeginEntry,
    SmpEndExport,
}

enum Status {
    Available,   // "available",
    Maintenance, // "maintenance",
    Retired,     // "retired",
}
struct BaseRecord {
    name: String,
    manufacturer: String,
    serial_number: String,
    // where it was found (in case of futur error)
    status: Status,
}
struct DroneRecord {
    base: BaseRecord,
    model: String,
    battery_capacity_mah: u32,
    flight_hours: f64,
}
struct RoverRecord {
    base: BaseRecord,
    // bool like in C++? :) or enum.
    is_drive_type_wheels_not_tracks: bool,
    mileage_km: f64,
    operating_hours: f64,
}
// ? use tuple
enum Record {
    Drone(DroneRecord),
    Rover(RoverRecord),
}

use std::collections::HashMap;
// the key hash is the id
type Records = HashMap<String, Record>;

/// try to read a file and put the content in a string
/// Source : https://doc.rust-lang.org/rust-by-example/std_misc/file/read_lines.html
/// TODO : directly suppress blank and comment line (but utf8 check)
fn read_file_to_lines(filename: &OsString) -> io::Result<io::Lines<io::BufReader<File>>> {
    let file = File::open(filename)?;
    // let mut contents = String::new();
    // file.read_to_string(&mut contents)?;
    Ok(io::BufReader::new(file).lines())
}

enum ParseError {
    UnknownError,
}

/// In a loop,
///  * extract usefull field by usefull field the data
///  * Check the correctness of this field,
///  * fill the current TSV with it
fn parse(lines: std::io::Lines<BufReader<File>>) -> Result<Records, ParseError> {
    for line in lines.map_while(Result::ok) {
        println!("{}", &line);
    }
    // loop on each lines
    // recursivity is possible too.
    let mut current_position: usize = 0;
    let mut parserState = StateMachineParser::SmpBlank;
    match parserState {
        StateMachineParser::SmpNewFile => unimplemented!(),
        StateMachineParser::SmpBlank => unimplemented!(),
        StateMachineParser::SmpBeginEntry => unimplemented!(),
        StateMachineParser::SmpEndExport => unimplemented!(),
    }
}

/// New file, looking for "CRAB 1"
fn on_new_file(data: &str, mut pos: usize) -> Result<String, std::io::Error> {
    return get_next_field(data, pos);
}
/// We are not in any data recording : looking for BEGIN
fn after_blank(data: &str, mut pos: usize) -> Result<String, std::io::Error> {
    return get_next_field(data, pos);
}

/// search for the next field
fn get_next_field(data: &str, mut pos: usize) -> Result<String, std::io::Error> {
    unimplemented!();
}

/// #TASK
///
/// [ ] parses the mysterious files, 🛸
///     [ ] create crab decoder
///     [ ] recovers valid records,
///         use docs/CRAB-FORMAT.txt)
///         [ ] start with device DRONE and ROVER
///         [ ] test with cargo run -- examples
///     [ ] recover a trustworthy TSV inventory from the last exports.
///     [ ] compare with old result
///
/// [ ] detects conflicting records,
/// After a bad record, look for the next well-formed `BEGIN DEVICE "id"` line to start fresh, or `END EXPORT` to stop importing from that file.
///     [ ] test this part
///
/// [ ] combine files together by directory
///
/// [ ] reports what went wrong
///
/// #GROUND RULES
/// * use Rust std lib only
///
/// #REMEMBER
/// * cargo fmt / audit / clippy
///
/// Note that evrything is working line by line, so we cut the file into lines directly
fn main() -> Result<(), ExitCode> {
    // analyse input arguments. When need 1 argument, a file or directory name.
    let args: Vec<OsString> = env::args_os().collect();

    if args.len() != 2 {
        eprintln!("Usage: {:?} <input-file or directory>", args[0]);
        return Err(ExitCode::EcImpossible);
    }
    // read the file
    let file_or_path = &args[1];
    match read_file_to_lines(file_or_path) {
        Ok(lines) => match parse(lines) {
            Ok(TSVList) => println!("Our list : {}", TSVList.len()),
            Err(ParseError) => println!("TODO Parse error"),
        },
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return Err(ExitCode::EcImpossible);
        }
    }

    // call the parser
    // save data
    return Ok(());
}
