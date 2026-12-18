use std::fs;
use std::process::Command;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{CpuidResult, __cpuid_count, _xgetbv};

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

#[cfg(target_arch = "x86_64")]
struct Probe {
    name: &'static str,
    leaf: u32,
    subleaf: u32,
    reg: Reg,
    bit: u32,
    os: OsNeeds,
    description: &'static str,
}

struct Feature {
    name: &'static str,
    supported: bool,
    description: &'static str,
}

#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
struct OsState {
    avx: bool,
    avx512: bool,
}

#[cfg(target_arch = "x86_64")]
const PROBES: &[Probe] = &[
    Probe {
        name: "sse2",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 26,
        os: OsNeeds::Nothing,
        description: "128-bit SSE2 integer and double-precision float instructions (x86-64 baseline)",
    },
    Probe {
        name: "sse3",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 0,
        os: OsNeeds::Nothing,
        description: "SSE3 horizontal add and move instructions",
    },
    Probe {
        name: "ssse3",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 9,
        os: OsNeeds::Nothing,
        description: "Supplemental SSE3 byte shuffle and multiply-add instructions",
    },
    Probe {
        name: "sse4.1",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 19,
        os: OsNeeds::Nothing,
        description: "SSE4.1 blend, insert, extract, and rounding instructions",
    },
    Probe {
        name: "sse4.2",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 20,
        os: OsNeeds::Nothing,
        description: "SSE4.2 string comparison and CRC32 instructions",
    },
    Probe {
        name: "popcnt",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 23,
        os: OsNeeds::Nothing,
        description: "Population count instruction",
    },
    Probe {
        name: "aes",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 25,
        os: OsNeeds::Nothing,
        description: "AES encryption and decryption instructions",
    },
    Probe {
        name: "pclmulqdq",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 1,
        os: OsNeeds::Nothing,
        description: "Carry-less multiplication, used by GCM and CRC code",
    },
    Probe {
        name: "cmpxchg16b",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 13,
        os: OsNeeds::Nothing,
        description: "16-byte compare and exchange (required by x86-64-v2)",
    },
    Probe {
        name: "movbe",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 22,
        os: OsNeeds::Nothing,
        description: "Byte-swapping load and store instructions (required by x86-64-v3)",
    },
    Probe {
        name: "rdrand",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 30,
        os: OsNeeds::Nothing,
        description: "Hardware random number generator",
    },
    Probe {
        name: "avx",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 28,
        os: OsNeeds::Avx,
        description: "256-bit AVX floating-point instructions",
    },
    Probe {
        name: "fma",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 12,
        os: OsNeeds::Avx,
        description: "Fused multiply-add on 128 and 256-bit vectors",
    },
    Probe {
        name: "f16c",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 29,
        os: OsNeeds::Avx,
        description: "Half-precision float conversion instructions",
    },
    Probe {
        name: "avx2",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 5,
        os: OsNeeds::Avx,
        description: "256-bit integer AVX2 instructions",
    },
    Probe {
        name: "bmi1",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 3,
        os: OsNeeds::Nothing,
        description: "Bit manipulation instructions 1 (ANDN, TZCNT, BEXTR)",
    },
    Probe {
        name: "bmi2",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 8,
        os: OsNeeds::Nothing,
        description: "Bit manipulation instructions 2 (PDEP, PEXT, BZHI)",
    },
    Probe {
        name: "adx",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 19,
        os: OsNeeds::Nothing,
        description: "Multi-precision add-with-carry instructions",
    },
    Probe {
        name: "sha",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 29,
        os: OsNeeds::Nothing,
        description: "SHA-1 and SHA-256 hardware acceleration",
    },
    Probe {
        name: "rdseed",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 18,
        os: OsNeeds::Nothing,
        description: "Hardware entropy source for seeding random generators",
    },
    Probe {
        name: "avx512f",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 16,
        os: OsNeeds::Avx512,
        description: "AVX-512 foundation instructions",
    },
    Probe {
        name: "avx512bw",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 30,
        os: OsNeeds::Avx512,
        description: "AVX-512 byte and word instructions",
    },
    Probe {
        name: "avx512cd",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 28,
        os: OsNeeds::Avx512,
        description: "AVX-512 conflict detection instructions",
    },
    Probe {
        name: "avx512dq",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 17,
        os: OsNeeds::Avx512,
        description: "AVX-512 doubleword and quadword instructions",
    },
    Probe {
        name: "avx512vl",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 31,
        os: OsNeeds::Avx512,
        description: "AVX-512 vector length extensions (128 and 256-bit forms)",
    },
    Probe {
        name: "avx512vnni",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 11,
        os: OsNeeds::Avx512,
        description: "AVX-512 vector neural network instructions",
    },
    Probe {
        name: "avx_vnni",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Eax,
        bit: 4,
        os: OsNeeds::Avx,
        description: "256-bit AVX-VNNI vector neural network instructions",
    },
    Probe {
        name: "vaes",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 9,
        os: OsNeeds::Avx,
        description: "Vector AES instructions for 256-bit registers",
    },
    Probe {
        name: "vpclmulqdq",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 10,
        os: OsNeeds::Avx,
        description: "Vector carry-less multiplication for 256-bit registers",
    },
    Probe {
        name: "gfni",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 8,
        os: OsNeeds::Nothing,
        description: "Galois field arithmetic instructions",
    },
    Probe {
        name: "lzcnt",
        leaf: 0x8000_0001,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 5,
        os: OsNeeds::Nothing,
        description: "Leading zero count instruction (LZCNT)",
    },
    Probe {
        name: "sha",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 29,
        os: OsNeeds::Sse,
        description: "SHA-1 and SHA-256 hardware acceleration",
    },
    Probe {
        name: "adx",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 19,
        os: OsNeeds::None,
        description: "Multi-precision add-with-carry instructions",
    },
    Probe {
        name: "rdseed",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 18,
        os: OsNeeds::None,
        description: "Hardware random seed generation",
    },
    Probe {
        name: "erms",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 9,
        os: OsNeeds::None,
        description: "Enhanced rep movsb and rep stosb for fast memory copies",
    },
    Probe {
        name: "gfni",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 8,
        os: OsNeeds::Sse,
        description: "Galois field instructions for crypto and error correction",
    },
    Probe {
        name: "vaes",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 9,
        os: OsNeeds::Avx,
        description: "Vectorized AES on 256-bit registers",
    },
    Probe {
        name: "vpclmulqdq",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 10,
        os: OsNeeds::Avx,
        description: "Vectorized carry-less multiply on 256-bit registers",
    },
    Probe {
        name: "avx512_vpopcntdq",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 14,
        os: OsNeeds::Avx512,
        description: "Vector population count on 32 and 64-bit lanes",
    },
    Probe {
        name: "avx512_bf16",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Eax,
        bit: 5,
        os: OsNeeds::Avx512,
        description: "bfloat16 vector dot products for ML workloads",
    },
    Probe {
        name: "fsrm",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 4,
        os: OsNeeds::None,
        description: "Fast short rep movsb",
    },
    Probe {
        name: "serialize",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 14,
        os: OsNeeds::None,
        description: "The serialize instruction for draining the pipeline",
    },
    Probe {
        name: "movbe",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 22,
        os: OsNeeds::None,
        description: "Byte-swapped loads and stores",
    },
    Probe {
        name: "f16c",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 29,
        os: OsNeeds::Avx,
        description: "Half-precision float conversion",
    },
];

/// Safe wrapper for CPUID. CPUID exists on every x86-64 CPU.
#[cfg(target_arch = "x86_64")]
#[allow(unused_unsafe)]
fn cpuid(
    leaf: u32,
    subleaf: u32,
) -> CpuidResult {
    unsafe { __cpuid_count(leaf, subleaf) }
}

/// Safe wrapper for the OSXSAVE bit (CPUID leaf 1, ECX bit 27).
#[cfg(target_arch = "x86_64")]
fn osxsave_enabled() -> bool {
    cpuid(1, 0).ecx & (1 << 27) != 0
}

/// Safe wrapper for XGETBV(0). Returns 0 when XSAVE is not enabled by the OS,
/// because executing XGETBV in that state would fault.
#[cfg(target_arch = "x86_64")]
#[allow(unused_unsafe)]
fn xgetbv0() -> u64 {
    if osxsave_enabled() {
        unsafe { _xgetbv(0) }
    } else {
        0
    }
}

/// Reads the highest standard and extended leaves the CPU supports.
#[cfg(target_arch = "x86_64")]
fn max_leaves() -> (u32, u32) {
    (cpuid(0, 0).eax, cpuid(0x8000_0000, 0).eax)
}

/// Reads XCR0 and reports whether the OS saves AVX and AVX-512 register state.
#[cfg(target_arch = "x86_64")]
fn os_state() -> OsState {
    let xcr0 = xgetbv0();
    OsState {
        avx: (xcr0 & 0x6) == 0x6,
        avx512: (xcr0 & 0xE6) == 0xE6,
    }
}

/// Checks the CPU bit for one probe, if the leaf exists.
#[cfg(target_arch = "x86_64")]
fn cpu_has(
    p: &Probe,
    max_leaf: u32,
    max_ext_leaf: u32,
) -> bool {
    let max = if p.leaf >= 0x8000_0000 {
        max_ext_leaf
    } else {
        max_leaf
    };
    if p.leaf > max {
        return false;
    }
    let r = cpuid(p.leaf, p.subleaf);
    let value = match p.reg {
        Reg::Eax => r.eax,
        Reg::Ebx => r.ebx,
        Reg::Ecx => r.ecx,
        Reg::Edx => r.edx,
    };
    (value >> p.bit) & 1 == 1
}

/// Checks whether the OS state allows the feature's registers to be used.
#[cfg(target_arch = "x86_64")]
fn os_allows(
    need: OsNeeds,
    os: OsState,
) -> bool {
    match need {
        OsNeeds::Nothing => true,
        OsNeeds::Avx => os.avx,
        OsNeeds::Avx512 => os.avx && os.avx512,
    }
}

/// Builds the report entry for one probe.
#[cfg(target_arch = "x86_64")]
fn probe_feature(
    p: &Probe,
    max_leaf: u32,
    max_ext_leaf: u32,
    os: OsState,
) -> Feature {
    Feature {
        name: p.name,
        supported: cpu_has(p, max_leaf, max_ext_leaf)
            && os_allows(p.os, os),
        description: p.description,
    }
}

#[cfg(target_arch = "x86_64")]
fn detect_features() -> Vec<Feature> {
    let (max_leaf, max_ext_leaf) = max_leaves();
    let os = os_state();
    PROBES
        .iter()
        .map(|p| probe_feature(p, max_leaf, max_ext_leaf, os))
        .collect()
}

#[cfg(not(target_arch = "x86_64"))]
fn detect_features() -> Vec<Feature> {
    Vec::new()
}

/// Runs `rustc --print target-features` and returns its output or an error message.
fn rustc_target_features() -> String {
    match Command::new("rustc")
        .args(["--print", "target-features"])
        .output()
    {
        Ok(out) if out.status.success() => {
            String::from_utf8_lossy(&out.stdout).into_owned()
        }
        Ok(out) => format!(
            "rustc failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ),
        Err(e) => format!("could not run rustc: {e}"),
    }
}

fn is_supported(
    features: &[Feature],
    name: &str,
) -> bool {
    features
        .iter()
        .any(|f| f.name == name && f.supported)
}

fn all_supported(
    features: &[Feature],
    names: &[&str],
) -> bool {
    names
        .iter()
        .all(|n| is_supported(features, n))
}

/// Picks the highest x86-64 level whose listed features are all present.
fn suggest_level(features: &[Feature]) -> &'static str {
    const V2: &[&str] = &[
        "sse3",
        "ssse3",
        "sse4.1",
        "sse4.2",
        "popcnt",
        "cmpxchg16b",
    ];
    const V3: &[&str] = &[
        "avx", "avx2", "bmi1", "bmi2", "fma", "f16c", "lzcnt",
        "movbe",
    ];
    const V4: &[&str] =
        &["avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"];

    if all_supported(features, V2)
        && all_supported(features, V3)
        && all_supported(features, V4)
    {
        "x86-64-v4"
    } else if all_supported(features, V2)
        && all_supported(features, V3)
    {
        "x86-64-v3"
    } else if all_supported(features, V2) {
        "x86-64-v2"
    } else {
        "x86-64"
    }
}

fn build_report(features: &[Feature]) -> String {
    let mut lines: Vec<String> = Vec::new();

    lines.push("cpu_feature_detect report".into());
    lines.push(format!(
        "Target: {}-{}",
        std::env::consts::ARCH,
        std::env::consts::OS
    ));
    lines.push(String::new());

    lines.push("Runtime detection (CPUID and XGETBV):".into());
    if features.is_empty() {
        lines.push(
            "  No x86-64 feature probes on this architecture."
                .into(),
        );
    }
    for f in features {
        let state = if f.supported { "yes" } else { "no" };
        lines.push(format!(
            "  {:<12} {:<4} {}",
            f.name, state, f.description
        ));
    }
    lines.push(String::new());

    lines.push(
        "Compiler target features (rustc --print target-features):"
            .into(),
    );
    for line in rustc_target_features().lines() {
        lines.push(format!("  {line}"));
    }
    lines.push(String::new());

    let level = suggest_level(features);
    lines.push("Suggested rustflags:".into());
    lines.push(format!("  Highest level: {level}"));
    lines.push("  Add to .cargo/config.toml:".into());
    lines.push("    [build]".into());
    lines.push(format!(
        "    rustflags = [\"-C\", \"target-cpu={level}\"]"
    ));
    if is_supported(features, "avx2") {
        lines.push("  To enable only AVX2 instead:".into());
        lines.push(
            "    rustflags = [\"-C\", \"target-feature=+avx2\"]"
                .into(),
        );
    }
    lines.push(String::new());
    lines.push(
        "Note: the level check covers only the features listed in this report. \
         Use a lower level if the compiler reports a missing feature."
            .into(),
    );

    lines.join("\n")
}

fn main() -> std::io::Result<()> {
    let features = detect_features();
    let report = build_report(&features);

    fs::write("cpu_report.txt", &report)?;
    print!("{report}");
    println!("\nReport written to cpu_report.txt");
    Ok(())
}
