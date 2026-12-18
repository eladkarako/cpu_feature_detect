use std::env;
use std::fs;
use std::process::Command;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{__cpuid, __cpuid_count, _xgetbv};

const REPORT_FILE: &str = "cpu_report.txt";

const LEVEL_V2: &[&str] =
    &["sse3", "ssse3", "sse4.1", "sse4.2", "popcnt"];
const LEVEL_V3: &[&str] =
    &["avx", "avx2", "bmi1", "bmi2", "f16c", "fma", "lzcnt"];
const LEVEL_V4: &[&str] =
    &["avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"];

struct Feature {
    name: &'static str,
    supported: bool,
    description: &'static str,
}

#[derive(Clone, Copy)]
enum Reg {
    Eax,
    Ebx,
    Ecx,
    Edx,
}

#[derive(Clone, Copy)]
enum OsNeeds {
    Nothing,
    Avx,
    Avx512,
}

struct Probe {
    name: &'static str,
    leaf: u32,
    subleaf: u32,
    reg: Reg,
    bit: u32,
    os: OsNeeds,
    description: &'static str,
}

const fn probe(
    name: &'static str,
    leaf: u32,
    subleaf: u32,
    reg: Reg,
    bit: u32,
    os: OsNeeds,
    description: &'static str,
) -> Probe {
    Probe {
        name,
        leaf,
        subleaf,
        reg,
        bit,
        os,
        description,
    }
}

const PROBES: &[Probe] = &[
    probe(
        "sse2",
        1,
        0,
        Reg::Edx,
        26,
        OsNeeds::Nothing,
        "128-bit integer and double-precision float SIMD. Baseline on all x86-64 CPUs.",
    ),
    probe(
        "sse3",
        1,
        0,
        Reg::Ecx,
        0,
        OsNeeds::Nothing,
        "Horizontal add and subtract instructions for floats.",
    ),
    probe(
        "pclmulqdq",
        1,
        0,
        Reg::Ecx,
        1,
        OsNeeds::Nothing,
        "Carry-less multiplication, used in GCM and CRC.",
    ),
    probe(
        "ssse3",
        1,
        0,
        Reg::Ecx,
        9,
        OsNeeds::Nothing,
        "Byte shuffles and horizontal integer operations.",
    ),
    probe(
        "fma",
        1,
        0,
        Reg::Ecx,
        12,
        OsNeeds::Avx,
        "Fused multiply-add, computing a*b+c with a single rounding step.",
    ),
    probe(
        "sse4.1",
        1,
        0,
        Reg::Ecx,
        19,
        OsNeeds::Nothing,
        "Blend, rounding, integer min/max, and packed compare instructions.",
    ),
    probe(
        "sse4.2",
        1,
        0,
        Reg::Ecx,
        20,
        OsNeeds::Nothing,
        "String comparison instructions and CRC32.",
    ),
    probe(
        "popcnt",
        1,
        0,
        Reg::Ecx,
        23,
        OsNeeds::Nothing,
        "Counts the set bits in an integer in one instruction.",
    ),
    probe(
        "aes",
        1,
        0,
        Reg::Ecx,
        25,
        OsNeeds::Nothing,
        "Hardware AES encryption and decryption rounds.",
    ),
    probe(
        "avx",
        1,
        0,
        Reg::Ecx,
        28,
        OsNeeds::Avx,
        "256-bit floating-point SIMD operations.",
    ),
    probe(
        "f16c",
        1,
        0,
        Reg::Ecx,
        29,
        OsNeeds::Avx,
        "Converts between 16-bit and 32-bit floats.",
    ),
    probe(
        "rdrand",
        1,
        0,
        Reg::Ecx,
        30,
        OsNeeds::Nothing,
        "Random numbers from the CPU's hardware random generator.",
    ),
    probe(
        "bmi1",
        7,
        0,
        Reg::Ebx,
        3,
        OsNeeds::Nothing,
        "Bit field extraction and manipulation, such as trailing-zero count and AND-NOT.",
    ),
    probe(
        "avx2",
        7,
        0,
        Reg::Ebx,
        5,
        OsNeeds::Avx,
        "256-bit integer SIMD operations, plus gathers and permutes.",
    ),
    probe(
        "bmi2",
        7,
        0,
        Reg::Ebx,
        8,
        OsNeeds::Nothing,
        "Variable-width shifts and parallel bit deposit and extract (pdep/pext).",
    ),
    probe(
        "rdseed",
        7,
        0,
        Reg::Ebx,
        18,
        OsNeeds::Nothing,
        "Hardware seed values for software random number generators.",
    ),
    probe(
        "adx",
        7,
        0,
        Reg::Ebx,
        19,
        OsNeeds::Nothing,
        "Two add-with-carry chains, which speed up big-integer arithmetic.",
    ),
    probe(
        "sha",
        7,
        0,
        Reg::Ebx,
        29,
        OsNeeds::Nothing,
        "Hardware SHA-1 and SHA-256 rounds.",
    ),
    probe(
        "gfni",
        7,
        0,
        Reg::Ecx,
        8,
        OsNeeds::Nothing,
        "Galois field arithmetic on bytes, used in some ciphers and error-correcting codes.",
    ),
    probe(
        "vaes",
        7,
        0,
        Reg::Ecx,
        9,
        OsNeeds::Avx,
        "AES on 256-bit and 512-bit vectors.",
    ),
    probe(
        "vpclmulqdq",
        7,
        0,
        Reg::Ecx,
        10,
        OsNeeds::Avx,
        "Carry-less multiplication on wider vectors.",
    ),
    probe(
        "avx512f",
        7,
        0,
        Reg::Ebx,
        16,
        OsNeeds::Avx512,
        "Foundation 512-bit SIMD instructions and masking. Required by the other AVX-512 features.",
    ),
    probe(
        "avx512dq",
        7,
        0,
        Reg::Ebx,
        17,
        OsNeeds::Avx512,
        "512-bit doubleword and quadword operations and float conversions.",
    ),
    probe(
        "avx512cd",
        7,
        0,
        Reg::Ebx,
        28,
        OsNeeds::Avx512,
        "Conflict detection, which helps vectorize scatter-style updates.",
    ),
    probe(
        "avx512bw",
        7,
        0,
        Reg::Ebx,
        30,
        OsNeeds::Avx512,
        "512-bit byte and word integer operations.",
    ),
    probe(
        "avx512vl",
        7,
        0,
        Reg::Ebx,
        31,
        OsNeeds::Avx512,
        "Applies AVX-512 operations to 128-bit and 256-bit vectors.",
    ),
    probe(
        "avx512vbmi",
        7,
        0,
        Reg::Ecx,
        1,
        OsNeeds::Avx512,
        "Byte permutation across 512-bit vectors.",
    ),
    probe(
        "avx512vnni",
        7,
        0,
        Reg::Ecx,
        11,
        OsNeeds::Avx512,
        "Integer dot-product instructions for neural network inference.",
    ),
    probe(
        "avx512bf16",
        7,
        1,
        Reg::Eax,
        5,
        OsNeeds::Avx512,
        "bfloat16 dot products and conversions for machine learning.",
    ),
    probe(
        "lzcnt",
        0x8000_0001,
        0,
        Reg::Ecx,
        5,
        OsNeeds::Nothing,
        "Counts leading zero bits in an integer.",
    ),
];

#[cfg(target_arch = "x86_64")]
fn detect_features() -> Vec<Feature> {
    let max_leaf = unsafe { __cpuid(0).eax };
    let max_ext_leaf = unsafe { __cpuid(0x8000_0000).eax };
    let osxsave = unsafe { __cpuid(1).ecx } & (1 << 27) != 0;

    // XCR0 tells us whether the OS saves the AVX and AVX-512 register state.
    let xcr0 = if osxsave { unsafe { _xgetbv(0) } } else { 0 };
    let avx_os = xcr0 & 0x6 == 0x6;
    let avx512_os = xcr0 & 0xE6 == 0xE6;

    PROBES
        .iter()
        .map(|p| {
            let max = if p.leaf >= 0x8000_0000 {
                max_ext_leaf
            } else {
                max_leaf
            };
            let cpu = p.leaf <= max && {
                let r = unsafe { __cpuid_count(p.leaf, p.subleaf) };
                let value = match p.reg {
                    Reg::Eax => r.eax,
                    Reg::Ebx => r.ebx,
                    Reg::Ecx => r.ecx,
                    Reg::Edx => r.edx,
                };
                (value >> p.bit) & 1 == 1
            };
            let os_ok = match p.os {
                OsNeeds::Nothing => true,
                OsNeeds::Avx => avx_os,
                OsNeeds::Avx512 => avx_os && avx512_os,
            };
            Feature {
                name: p.name,
                supported: cpu && os_ok,
                description: p.description,
            }
        })
        .collect()
}

#[cfg(not(target_arch = "x86_64"))]
fn detect_features() -> Vec<Feature> {
    Vec::new()
}

fn is_supported(
    features: &[Feature],
    name: &str,
) -> bool {
    features
        .iter()
        .any(|f| f.supported && f.name == name)
}

fn all_supported(
    features: &[Feature],
    names: &[&str],
) -> bool {
    names
        .iter()
        .all(|name| is_supported(features, name))
}

fn best_level(features: &[Feature]) -> Option<&'static str> {
    if all_supported(features, LEVEL_V4)
        && all_supported(features, LEVEL_V3)
        && all_supported(features, LEVEL_V2)
    {
        Some("x86-64-v4")
    } else if all_supported(features, LEVEL_V3)
        && all_supported(features, LEVEL_V2)
    {
        Some("x86-64-v3")
    } else if all_supported(features, LEVEL_V2) {
        Some("x86-64-v2")
    } else {
        None
    }
}

fn compiler_features() -> String {
    let rustc =
        env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    match Command::new(rustc)
        .args(["--print", "target-features"])
        .output()
    {
        Ok(out) if out.status.success() => {
            String::from_utf8_lossy(&out.stdout).into_owned()
        }
        Ok(out) => format!(
            "rustc failed: {}\n",
            String::from_utf8_lossy(&out.stderr).trim()
        ),
        Err(e) => format!("Could not run rustc: {e}\n"),
    }
}

fn suggested_rustflags(features: &[Feature]) -> String {
    let mut s = String::from(
        "SUGGESTED RUSTFLAGS FOR THIS CPU\n================================\n",
    );

    match best_level(features) {
        Some(level) => {
            s += &format!(
                "Highest level supported: {level}\n\nAdd to .cargo/config.toml:\n\n[build]\nrustflags = [\"-C\", \"target-cpu={level}\"]\n"
            );
        }
        None => {
            s += "No x86-64 level is fully supported. Leave rustflags unset.\n";
        }
    }

    if is_supported(features, "avx2") {
        s += "\nOr enable only AVX2:\n\n[build]\nrustflags = [\"-C\", \"target-feature=+avx2\"]\n";
    }

    s += "\nWarning: a binary built for a level will crash on CPUs missing its features.\n";
    s += "The report checks the main features of each level, not every requirement (for example movbe and cmpxchg16b), so test on the target machine.\n";
    s
}

fn build_report(features: &[Feature]) -> String {
    let supported = features
        .iter()
        .filter(|f| f.supported)
        .count();
    let mut r = String::new();

    r += "CPU FEATURE REPORT\n==================\n";
    r += &format!("Architecture: {}\n", env::consts::ARCH);
    r += &format!("Operating system: {}\n", env::consts::OS);
    r += &format!("Features checked: {}\n", features.len());
    r += &format!("Supported: {supported}\n\n");

    for f in features {
        let status = if f.supported {
            "supported"
        } else {
            "not supported"
        };
        r += &format!(
            "{} [{}]\n    {}\n\n",
            f.name, status, f.description
        );
    }

    r +=
        "COMPILER TARGET FEATURES (rustc --print target-features)\n";
    r +=
        "========================================================\n";
    r += &compiler_features();
    r += "\n";
    r += &suggested_rustflags(features);
    r
}

fn main() -> std::io::Result<()> {
    let features = detect_features();
    let report = build_report(&features);

    print!("{report}");
    fs::write(REPORT_FILE, &report)?;
    println!("\nReport saved to {REPORT_FILE}");
    Ok(())
}
