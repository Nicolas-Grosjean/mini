# Milestones

You have about 10 hours each in a team of three. Start with a small tool that works on clean inputs, then teach it to handle the messy ones. Write tests as you go rather than leaving them until the end.

Milestones 1–4 are required to pass. Follow [INV-001](TASK.md) for the exact rules; the stretch goals below are optional.

## 1. Recover a clean inventory

Parse both device types (`DRONE` and `ROVER`) and produce TSV: one device per row, with fields separated by tab characters. Use the column names and order from the ticket, including its first row of column names.
Support CRAB's quoting, comments, whitespace, and line endings. Preserve spaces inside strings, and decode doubled quotes: `"The ""Blue"" Edition"` becomes `The "Blue" Edition`.

You're done when `cargo run -- examples/` produces the supplied expected values and exits successfully.
Row order does not matter.

## 2. Reject bad records and keep going

Next, validate required fields, their types and values, and section order: `COMMON` first, then exactly one `DRONE` or `ROVER` section.
You should reject unknown, misplaced, or repeated fields and sections.
A device record starts with `BEGIN DEVICE "id"` and finishes with `END DEVICE`; `id` stands for the device's actual ID.
Follow the ticket's recovery rules: keep complete valid records and discard invalid or unfinished ones.
After a bad record, look for the next well-formed `BEGIN DEVICE "id"` line to start fresh, or `END EXPORT` to stop importing from that file.
One bad record or file shouldn't stop you from processing the rest. Report the problems at the end.

You're done when your tests show that you keep valid records before and after a rejected one.
Check the start and end of each file separately:

- The file header is the `CRAB 1` line. It must be the first line that isn't blank or a comment. If it's missing or different (for example, `CRAB 0`), report the problem and skip the whole file.
- The closing marker is `END EXPORT`. If it's missing, report the problem but keep complete, valid records that ended with `END DEVICE`. Discard any unfinished final record.

## 3. Combine the exports

Now bring the files together. Search the directory and its subdirectories for regular `.crab` files; ignore other extensions.
If you find the same valid device more than once, output it only once.
If valid records share an ID but disagree on any field, report the conflict and leave that ID out entirely—even if another matching copy turns up later.
An invalid record doesn't count as a conflicting copy. The result should be the same whichever file you read first.

You're done when you can process the whole `export/` folder and your tests cover duplicates, conflicts, and recovery across files.

## 4. Make it usable

Make your tool useful to someone who didn't write it. Accept one directory argument, as in `cargo run -- export/`.
Write only TSV to stdout (standard output), and send error messages to stderr (standard error) at the end.
Use exit code `0` for success, `1` for processing errors or conflicts, and `2` for missing or extra arguments.
With code `1`, still output the TSV column names and any recovered devices. With code `2`, don't output TSV.
Try running it with no argument, too many arguments, a path that doesn't exist, a file instead of a directory, and a directory with no `.crab` files.
Do the error messages help you find and understand the problem?

You're done when another team can run your tool and tests by following your instructions.
Your tests should cover successful imports, validation, recovery, and conflicts.
Stick to the standard library and leave the supplied inputs unchanged.

## If you have time: filesystem edge cases

Happy with the basics?
Wellll, remember that we talked about filesystems being weird? 
Try handling these too. They're optional; you don't need them to pass.

- Filenames or directory arguments that aren't valid UTF-8.
- Files or directories you don't have permission to read, including the input directory itself.
- Symbolic links: ignore them, including broken links and links that form cycles.
- Reading or writing that fails partway through a run.

For milestones 1–4, you can assume that files and directories are readable, paths are valid UTF-8, there are no symbolic links, and reads and writes succeed.
That doesn't mean the contents are valid: recovering from invalid UTF-8 inside a record is still required. ;)

## Checking your progress

Use the clean example to get started, then write your own small inputs to test what might go wrong. Keep these separate from the supplied exports.
For each test, decide which devices you expect to recover and which problems you expect to report.
When you discover a new edge case, add a test for it.

To pass, complete milestones 1–4, include your own tests and run instructions, and give users helpful error messages.
Leave YAML, TOML, and SQLite for later; they're not part of this assignment.
