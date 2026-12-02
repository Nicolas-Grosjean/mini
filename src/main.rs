use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io::Read;

#[derive(Debug)]
enum ExitCode {
    // EcSuccess = 0,
    EcErrors = 1,
    EcImpossible = 2,
}

enum StateMachineParser {
    SmpBlank,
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
    is_drive_type_wheels_not_tracks: bool,
    mileage_km: u64,
    operating_hours: u64,
}
enum Record {
    Drone(DroneRecord),
    Rover(RoverRecord),
}

use std::collections::HashMap;
// the key hash is the id
type Records = HashMap<String, Record>;

/// try to read a file and put the content in a string
fn read_file_to_string(filename: &OsString) -> Result<String, std::io::Error> {
    let mut file = File::open(filename)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

enum ParseError {
    UnknownError,
}

/// In a loop,
///  * extract usefull field by usefull field the data
///  * Check the correctness of this field,
///  * fill the current TSV with it
fn parse(data: &str) -> Result<Records, ParseError> {
    // loop on each data
    // recursivity is possible too.
    let mut parserState = StateMachineParser::SmpBlank;
    match parserState {
        StateMachineParser::SmpBlank => after_blank(),
    }
}

/// We are not in any data recording : looќing for BEGIN
fn after_blank(data: &str, mut pos: usize) -> Result<String, std::io::Error> {
    return get_next_field(data, pos);
}

/// search for the next field
fn get_next_field(data: &str, mut pos: usize) -> Result<String, std::io::Error> {}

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
fn main() -> Result<(), ExitCode> {
    // analyse input arguments. When need 1 argument, a file or directory name.
    let args: Vec<OsString> = env::args_os().collect();

    if args.len() != 2 {
        eprintln!("Usage: {:?} <input-file or directory>", args[0]);
        return Err(ExitCode::EcImpossible);
    }
    // read the file
    let file_or_path = &args[1];
    match read_file_to_string(file_or_path) {
        Ok(contents) => println!("File Contents:\n{}", contents),
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return Err(ExitCode::EcImpossible);
        }
    }

    match parse(&contents) {
        Ok(TSVList) => println!("Our list : {}", TSVList),
        Err(ParseError) => println!("TODO Parse error"),
    }

    // call the parser
    // save data
    return Ok(());
}
