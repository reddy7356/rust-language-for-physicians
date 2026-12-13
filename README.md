# Rust for physicians: a practical tutorial

Learn Rust by building a small patient-data program. This tutorial follows the
domain-first approach in our lessons: start with a problem, introduce the Rust
feature that solves it, and immediately try it. Some Python comparisons are
included where useful.

> **Education only:** This project uses fictional data. It is not a medical
> device and must not be used for clinical decisions or with real patient
> information. The example flags use arbitrary teaching thresholds, not a
> validated protocol. They ignore clinical context and do not diagnose,
> determine urgency, or recommend treatment. No flags does not mean a patient
> is safe. A number accepted by the program is not necessarily a valid or safe
> clinical reading.

## 1. Set up and run

### Step 1: Install the tools

1. Install [Visual Studio Code](https://code.visualstudio.com/). It is the
   editor where you will read and change the code.
2. Install Rust using the instructions at [rustup.rs](https://rustup.rs/).
   Choose the instructions for your operating system and follow the installer.
   This installs both the Rust compiler (`rustc`) and Cargo, the tool that
   builds and runs Rust projects. Windows may also need the build tools
   mentioned by the installer.
3. If VS Code was already open, close and reopen it after installing Rust so
   its terminal can pick up the installation.

Already installed Rust? You can check it in Step 4.

### Step 2: Download the project

1. Open this repository's page on GitHub in your browser.
2. Select the green **Code** button, then **Download ZIP**.
3. Find the ZIP in your Downloads folder and extract it. The extracted folder
   may be named `rust-language-for-physicians-main`.

You do not need to install Git for these steps.

### Step 3: Open the project in VS Code

1. Open VS Code.
2. Select **File → Open Folder...**.
3. Select the *extracted* `rust-language-for-physicians-main` folder, not the
   ZIP file, and choose **Open**. If prompted about trusting the folder, review
   the prompt and choose whether to trust it.
4. In the Explorer panel on the left, check that you can see `Cargo.toml` and
   the `src` folder. If not, open the folder that contains them.
5. Select **Terminal → New Terminal** from the top menu. A panel opens at the
   bottom of VS Code. This is where you type commands and see their output.

Click inside the terminal, type each command below, and press **Enter** after
each one. Do not type the prompt (the text or symbol shown before the cursor).

### Step 4: Check Rust and your folder

In the VS Code terminal, run:

```sh
rustc --version
cargo --version
```

Each command should print a version number. If either says the command was not
found, complete the installation in Step 1 and reopen VS Code. If it still
fails, consult the installation instructions for your operating system.

Now check where the terminal is and which files it can see:

```sh
pwd
ls
```

These commands work in macOS/Linux terminals and in Windows PowerShell, VS
Code's usual Windows terminal. `pwd` shows the current folder; `ls` lists its
contents. Look for `Cargo.toml` and `src` in the listing.

If you do not see them, use **File → Open Folder...** to open the extracted
project folder and select **Terminal → New Terminal** again. Alternatively,
type `cd` followed by the path to the folder containing `Cargo.toml`, in
quotes if the path contains spaces. For example, on macOS:

```sh
cd ~/Downloads/rust-language-for-physicians-main
```

The actual folder location or name may differ. Run `ls` again to confirm.

### Step 5: Run the program

With the terminal in the folder containing `Cargo.toml`, type:

```sh
cargo run
```

The first run compiles the program; subsequent runs rebuild it when needed.
The end of the output should include:

```text
Could not load Casey: invalid heart rate: invalid digit found in string
Patient: Avery
  Heart rate: 72 bpm
  Oxygen saturation: 98%
  Example rules: no flags (not a clinical assessment)
Patient: Blair
  Heart rate: 115 bpm
  Oxygen saturation: not recorded
  Example rule: oxygen saturation is missing
Patient: Drew
  Heart rate: 125 bpm
  Oxygen saturation: 90%
  Example flag: heart rate is at least 120 bpm
  Example flag: oxygen saturation is at most 92%
```

Cargo prints build messages as well; their details can vary. Casey's invalid
input is reported before the patient reports because the program first loads
all the samples, then prints the accepted records.

**VS Code edits; it does not automatically run your code.** After changing a
file, save it with **File → Save**, then run `cargo run` again in the
terminal. If Cargo says it cannot find `Cargo.toml`, return to Step 4 and
check the terminal's current folder.

## 2. Start with one measurement

Read this standalone example; to try it without modifying the project, create
`hello.rs` in a separate practice folder:

```rust
fn main() {
    let heart_rate = 72;
    println!("Heart rate: {} bpm", heart_rate);
}
```

Save the file. Open that practice folder in VS Code and open a new terminal as
in Step 3. Check that `ls` shows `hello.rs`, then compile it:

```sh
rustc hello.rs
```

If compilation succeeds, run `./hello` on macOS/Linux or `.\hello.exe` in
Windows PowerShell. The terminal should print `Heart rate: 72 bpm`. Here
`hello.rs` is the source file; `rustc` produces a separate executable.

`fn main()` is the program's entry point. `let` creates a binding, and
`println!` prints a line; `!` marks a macro. Rust infers the integer type here.
Unlike Python, bindings are immutable by default: use `let mut` if you need to
change the value.

**Try it:** change `72` to another fictional value, compile, and run again.
Then try assigning a second value to `heart_rate`; read the compiler message
and fix it using `mut`.

## 3. Represent missing data

An unrecorded oxygen saturation is not the same as zero. Rust's `Option<T>`
expresses this distinction explicitly:

```rust
let recorded: Option<u8> = Some(98);
let missing: Option<u8> = None;
```

Here `u8` is an unsigned 8-bit integer. In `src/vitals.rs`, `Vitals` stores
heart rate as `u16` and oxygen saturation as `Option<u8>`. In
`src/patient.rs`, `match` handles both possibilities:

```rust
match self.vitals.oxygen_saturation {
    Some(value) => println!("  Oxygen saturation: {value}%"),
    None => println!("  Oxygen saturation: not recorded"),
}
```

Unlike a Python `None` check, Rust requires the `match` to cover all variants.
**Try it:** change Blair's `None` in `src/main.rs` to `Some("97")`, run the
program, and then change it back. Notice that the sample contains text; the
stored measurement is a number.

## 4. Parse text and handle errors

In real programs, input may not be a number. `Vitals::from_text` parses text
into numbers and returns `Result<Vitals, String>`: `Ok(vitals)` on success or
`Err(message)` on failure. In `src/vitals.rs`:

```rust
let heart_rate = heart_rate
    .parse::<u16>()
    .map_err(|error| format!("invalid heart rate: {error}"))?;
```

`parse` can fail, `map_err` adds context, and `?` returns the error to the
caller instead of continuing. Oxygen saturation is also checked to be in the
representable percentage range 0–100; this is a data-format check, **not** a
clinical assessment. `u16` rejects negative and out-of-range integers, but
the program does not check whether a heart rate is clinically plausible.
`main` uses `match` to print errors and keep processing other samples.

**Try it:** change Casey's heart rate to `"80"` and run again. Then give Casey
an oxygen saturation of `Some("101")` and observe the error. Restore the
original samples when finished.

## 5. Organize patients and understand ownership

The project is small enough to explore file by file:

```text
Cargo.toml       project metadata
src/main.rs      fictional samples, loading, and reporting
src/vitals.rs    measurements, parsing, and tests
src/patient.rs   patient type and report method
src/assessment.rs illustrative rules and tests
```

`mod vitals;` tells Rust to load the module from `src/vitals.rs`; it does not
create the file. `use` brings names into scope, while `pub` makes selected
items accessible to other modules.

`Patient` groups a name and `Vitals` in a `struct`. `Patient::new` creates an
owned `String` from a borrowed `&str` and takes ownership of `Vitals`. Patients
are stored in a `Vec<Patient>`. `for patient in &patients` borrows the
collection rather than consuming it, and `print_report(&self)` borrows each
patient so the report can read it without taking ownership.

**Try it:** add another fictional tuple to `samples` in `src/main.rs`, run the
program, and trace it from text to `Vitals`, then `Patient`, then report.
What happens if its oxygen saturation is `None`?

## 6. Explore illustrative clinical rules

The teaching example checks two invented thresholds for adult vital-sign
measurements: heart rate **at least 120 bpm** and oxygen saturation **at most
92%**. These numbers make the code concrete; they are not a validated clinical
decision rule, and they omit context such as baseline, age, symptoms and
measurement quality. The program does not interpret blood pressure, make a
diagnosis, assign urgency, or recommend action.

Open `src/assessment.rs`. `assess(&Vitals)` borrows measurements and returns a
`Vec<Finding>`. `Finding` is an `enum` describing the two example flags and a
missing oxygen value. An `if` checks heart rate; `match` checks all oxygen
cases, including `None`:

```rust
match vitals.oxygen_saturation {
    Some(value) if value <= 92 => findings.push(Finding::OxygenExampleThreshold),
    None => findings.push(Finding::OxygenNotRecorded),
    Some(_) => {}
}
```

The guard `if value <= 92` narrows the first `Some` case, while `Some(_)`
handles all remaining recorded values. Multiple findings are retained. The
report prints “no flags” only when neither threshold is crossed and oxygen is
recorded; it never labels that result normal or safe.

**Try it:** change Drew's oxygen saturation from `"90"` to `"93"` and run
again. The oxygen flag disappears, but the heart-rate flag remains. Try
`None`: the report identifies missing data rather than treating it as a
measurement. Restore the sample afterward.

## 7. Test your assumptions

From the folder containing `Cargo.toml`, run:

```sh
cargo test
```

The tests in `src/vitals.rs` check recorded and missing values, invalid text,
out-of-range percentages, and percentage boundaries. The tests in
`src/assessment.rs` check both sides of each illustrative threshold, exact
boundaries, missing oxygen, and multiple flags. These tests check that the
code matches the example rules, not that those rules are clinically valid.
**Try it:** add a test that a negative heart rate such as `"-1"` returns an
error, then run the tests again. The existing parsing uses `u16`, so the test
should pass.

## Where to go next

Extend the project in small steps: add an optional temperature, write tests for
its input handling, or build a separate report module. Later, explore
`HashMap`, file I/O, traits, and iterators when the application needs them.
Keep examples fictional and avoid treating the flags as medical advice.
Use the repository's Discussions for questions and to share what you learned.
