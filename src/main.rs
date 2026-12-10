use std::env;
use std::ffi::OsString;
use std::fs;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

// use std::iter::MapWhile;

#[derive(Debug)]
enum ExitCode {
    // EcSuccess = 0,
    EcErrors = 1,
    EcImpossible = 2,
}
// error list :
// file, line number, error type + id?
/// SmpNewFile : Just open a new file,
///              GOOD : CRAB 1 --> SmpNewRecord
///              WARNING : EOF (empty file)
///              NEUTRAL : blank and comment
/// SmpNewRecord Looking for next record
///              GOOD : BEGIN DEVICE "<string>" --> SmpBegin
///              GOOD : END EXPORT --> SmpFileEnd
///              WARNING : EOF --> ***TODO***
///              NEUTRAL : blank and comment
/// SmpNewEntry: GOOD : COMMON -> SmpCommon
///              NEUTRAL : blank and comment
/// SmpCommon  : GOOD : name =
///              GOOD : manufacturer =
///              GOOD : serial_number =
///              GOOD : maintenance =
#[derive(PartialEq)]
enum StateMachineParser {
    SmpNewFile,
    SmpNewRecord,
    SmpNewEntry,
    SmpCommon,
}

enum Status {
    Available,   // "available",
    Maintenance, // "maintenance",
    Retired,     // "retired",
}
#[derive(Default)]
struct BaseRecord {
    name: Option<String>,
    manufacturer: Option<String>,
    serial_number: Option<String>,
    status: Option<Status>,
}
impl BaseRecord {
    fn reset(&mut self) {
        self.name = None;
        self.manufacturer = None;
        self.serial_number = None;
        self.status = None;
    }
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

enum Record {
    Drone(DroneRecord),
    Rover(RoverRecord),
}

use std::collections::HashMap;
// the key hash is the id
type Records = HashMap<String, Record>;
type LineIterator = std::iter::MapWhile<
    std::io::Lines<std::io::BufReader<File>>,
    fn(Result<String, std::io::Error>) -> Option<String>,
>;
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

enum TypeOfLine {
    TOLCrab1,
    TOLEmpty,
    TOLComment,
    TOLCommon,
    TOLRover,
    TOLDrone,
    TOLBeginEntryId(String),
    TOLData((String, String)),

    TOLUnknown,
}
fn type_of_line(current_line: &str) -> TypeOfLine {
    let dry_line = current_line.trim();
    const BEGIN_DEV: &str = "BEGIN DEVICE ";
    if dry_line.len() == 0 {
        return TypeOfLine::TOLEmpty; // ~~~~~~~~~~~~~~~~~>>>>
    } else if dry_line.chars().next() == Some(';') {
        return TypeOfLine::TOLComment; // ~~~~~~~~~~~~~~~~~>>>>
    } else if dry_line.starts_with(BEGIN_DEV) {
        let id = dry_line.strip_prefix(BEGIN_DEV).unwrap().trim();
        // ***TODO*** Check id validity (CRAB-FORMAT 4. )
        return TypeOfLine::TOLBeginEntryId(id.to_string()); // ~~~~~~~~~~~~~~~~~>>>>
    } else {
        match dry_line.split_once('=') {
            None => {
                match dry_line {
                    "COMMON" => return TypeOfLine::TOLCommon, // ~~~~~~~~~~~~~~~~~>>>>
                    "CRAB 1" => return TypeOfLine::TOLCrab1,  // ~~~~~~~~~~~~~~~~~>>>>
                    "DRONE" => return TypeOfLine::TOLDrone,   // ~~~~~~~~~~~~~~~~~>>>>
                    "ROVER" => return TypeOfLine::TOLRover,   // ~~~~~~~~~~~~~~~~~>>>>
                    // TODO "END DEVICE" => return TypeOfLine::TOLEndDevice, // ~~~~~~~~~~~~~~~~~>>>>
                    // TODO "END EXPORT" => return TypeOfLine::TOLEndExport, // ~~~~~~~~~~~~~~~~~>>>>
                    _ => return TypeOfLine::TOLUnknown, // ~~~~~~~~~~~~~~~~~>>>>
                }
            }
            Some((key, value)) => {
                return TypeOfLine::TOLData((key.trim().to_string(), value.trim().to_string()))
            } // ~~~~~~~~~~~~~~~~~>>>>
        }
    }
}

/// In a loop,
///  * extract usefull field by usefull field the data
///  * Check the correctness of this field,
///  * fill the current TSV with it
fn parse(lines: std::io::Lines<BufReader<File>>) -> Result<Records, ParseError> {
    // fn parse(lines: std::io::Lines<BufReader<File>>) {
    // let mut lines: std::iter::MapWhile< std::io::Lines<std::io::BufReader<File>>, fn(Result<String, std::io::Error>) -> Option<String>, > = lines.map_while(Result::ok);
    // let mut lines = lines.map_while(Result::ok);
    // let mut lines: LineIterator = lines.map_while(Result::ok);
    let mut parserState = StateMachineParser::SmpNewFile;
    let mut common = BaseRecord::default();
    for line in lines.map_while(Result::ok) {
        // check the line type
        println!("{}", &line);

        match type_of_line(&line) {
            TypeOfLine::TOLCrab1 => {
                if parserState == StateMachineParser::SmpNewFile {
                    parserState = StateMachineParser::SmpNewRecord;
                } else {
                    todo!("Unexpected CRAB 1");
                }
            }
            TypeOfLine::TOLEmpty => {}
            TypeOfLine::TOLComment => {}
            TypeOfLine::TOLBeginEntryId(id) => todo!("begin device {}", id),
            TypeOfLine::TOLCommon => {
                if parserState == StateMachineParser::SmpNewEntry {
                    parserState = StateMachineParser::SmpCommon;
                    common.reset();
                } else {
                    todo!("Unexpected COMMON");
                }
            }
            TypeOfLine::TOLData((key, vaļue)) => todo!(),
            TypeOfLine::TOLRover => todo!(),
            TypeOfLine::TOLDrone => todo!(),
            TypeOfLine::TOLUnknown => todo!(),
        }
    }
    // let line = lines.next();
    // println!("{:?}", &line);

    todo!()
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
/// Note that everything is working line by line, so we cut the file into lines directly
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

// For directories and test :
// sources : https://brights.sana.ai/program/2eefd4cf-d92a-4db2-9a7e-14d24f860792/s/bqPRXnnDpnyA/file:wG7iT8arxFqd
// Read directory :
fn read_entries(path: &Path) -> io::Result<Vec<fs::DirEntry>> {
    let mut entries = Vec::new();
    // First failure point: open the directory.
    for entry in fs::read_dir(path)? {
        // Second: read an individual entry.
        entries.push(entry?);
    }
    Ok(entries)
}
// Inside list_directory's loop; output is &mut impl io::Write.
// writeln!(
// output,
// "{}{} {:>10} {:>12} {}",
// kind,
// permissions,
// meta.len(),
// timestamp(modified),
// entry.file_name().to_string_lossy(),
// )
// .map_err(|error| AppError::new("write listing for", path, error))?;
// writeln! adds a newline and returns output errors instead of panicking.
