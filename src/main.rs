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

/// try to read a file and put the content in a string
fn read_file_to_string(filename: &OsString) -> Result<String, std::io::Error> {
    let mut file = File::open(filename)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

/// In a loop,
///  * extract usefull field by usefull field the data
///  * Check the correctness of this field,
///  * fill the current TSV with it
fn parse(data: &str) -> Result<TSVList, ParseError> {
    // loop on each data
    match get_next_field(data: &str, pos: mut usize){
    };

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

    // call the parser
    // save data
    return Ok(());
}
