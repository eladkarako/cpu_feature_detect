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
    Sse,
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
        name: "adx",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 19,
        os: OsNeeds::Nothing,
        description: "Multi-precision add-with-carry instructions (ADCX and ADOX), which let two carry chains run in parallel for big-number arithmetic",
    },
    Probe {
        name: "aes",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 25,
        os: OsNeeds::Sse,
        description: "AES encryption and decryption round instructions (AESENC, AESDEC and related), which operate on 128-bit XMM registers",
    },
    Probe {
        name: "avx",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 28,
        os: OsNeeds::Avx,
        description: "256-bit AVX floating-point instructions using the YMM registers, which the OS must enable through XSAVE state management",
    },
    Probe {
        name: "avx2",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 5,
        os: OsNeeds::Avx,
        description: "256-bit integer SIMD instructions extending most integer operations to YMM registers",
    },
    Probe {
        name: "avx512_bf16",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Eax,
        bit: 5,
        os: OsNeeds::Avx512,
        description: "AVX-512 bfloat16 instructions for vector dot products and conversions, aimed at machine learning inference and training",
    },
    Probe {
        name: "avx512_bitalg",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 12,
        os: OsNeeds::Avx512,
        description: "AVX-512 bit manipulation instructions, including per-byte and per-word population count and bit shuffle operations",
    },
    Probe {
        name: "avx512_fp16",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 23,
        os: OsNeeds::Avx512,
        description: "AVX-512 half-precision (FP16) floating-point arithmetic for 512-bit and shorter vectors",
    },
    Probe {
        name: "avx512_ifma",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 21,
        os: OsNeeds::Avx512,
        description: "AVX-512 integer fused multiply-add on 52-bit precision lanes, used in big-integer and cryptographic arithmetic",
    },
    Probe {
        name: "avx512_vbmi",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 1,
        os: OsNeeds::Avx512,
        description: "AVX-512 vector byte manipulation instructions for arbitrary byte-level permutation across full registers",
    },
    Probe {
        name: "avx512_vbmi2",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 6,
        os: OsNeeds::Avx512,
        description: "AVX-512 byte and word compress and expand instructions, which pack or spread selected elements under a mask",
    },
    Probe {
        name: "avx512_vnni",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 11,
        os: OsNeeds::Avx512,
        description: "AVX-512 vector neural network instructions for fused 8-bit and 16-bit integer multiply-accumulate, used in quantized inference",
    },
    Probe {
        name: "avx512_vp2intersect",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 8,
        os: OsNeeds::Avx512,
        description: "AVX-512 vector pair intersection, which computes the matching elements of two integer vectors in a single instruction",
    },
    Probe {
        name: "avx512_vpopcntdq",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 14,
        os: OsNeeds::Avx512,
        description: "AVX-512 vector population count on 32-bit and 64-bit lanes, counting set bits in each element in parallel",
    },
    Probe {
        name: "avx512bw",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 30,
        os: OsNeeds::Avx512,
        description: "AVX-512 byte and word instructions, extending integer operations on 8-bit and 16-bit elements to 512-bit vectors",
    },
    Probe {
        name: "avx512cd",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 28,
        os: OsNeeds::Avx512,
        description: "AVX-512 conflict detection instructions, which find duplicate indices within a vector so scatter-update loops can be vectorized safely",
    },
    Probe {
        name: "avx512dq",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 17,
        os: OsNeeds::Avx512,
        description: "AVX-512 doubleword and quadword instructions, adding 32-bit and 64-bit integer conversions and floating-point operations",
    },
    Probe {
        name: "avx512f",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 16,
        os: OsNeeds::Avx512,
        description: "AVX-512 foundation instructions, the base 512-bit SIMD extension that all other AVX-512 subsets build on",
    },
    Probe {
        name: "avx512vl",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 31,
        os: OsNeeds::Avx512,
        description: "AVX-512 vector length extensions, allowing the other AVX-512 subsets to be used on 128-bit and 256-bit operands",
    },
    Probe {
        name: "avx_ifma",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Eax,
        bit: 23,
        os: OsNeeds::Avx,
        description: "AVX-VEX 256-bit integer fused multiply-add on 52-bit precision lanes, the YMM counterpart of AVX-512 IFMA",
    },
    Probe {
        name: "avx_ne_convert",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Edx,
        bit: 5,
        os: OsNeeds::Avx,
        description: "Conversion between bfloat16, FP16, and FP32 formats that does not raise floating-point exceptions, useful for ML data pipelines",
    },
    Probe {
        name: "avx_vnni",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Eax,
        bit: 4,
        os: OsNeeds::Avx,
        description: "256-bit AVX-VNNI vector neural network instructions, VEX-encoded fused integer multiply-accumulate on YMM registers",
    },
    Probe {
        name: "avx_vnni_int16",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Edx,
        bit: 10,
        os: OsNeeds::Avx,
        description: "AVX-VNNI-INT16 instructions for signed and unsigned 16-bit integer dot products on YMM registers",
    },
    Probe {
        name: "avx_vnni_int8",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Edx,
        bit: 4,
        os: OsNeeds::Avx,
        description: "AVX-VNNI-INT8 instructions for mixed signed and unsigned 8-bit integer dot products on YMM registers",
    },
    Probe {
        name: "bmi1",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 3,
        os: OsNeeds::Nothing,
        description: "Bit manipulation instructions 1 (ANDN, BEXTR, BLSI, BLSMSK, BLSR, TZCNT), operating on general-purpose registers",
    },
    Probe {
        name: "bmi2",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 8,
        os: OsNeeds::Nothing,
        description: "Bit manipulation instructions 2 (BZHI, MULX, PDEP, PEXT, RORX, SARX, SHLX, SHRX), operating on general-purpose registers",
    },
    Probe {
        name: "cldemote",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 25,
        os: OsNeeds::None,
        description: "Cache line demotion hint that moves a line from private caches to a shared cache level, reducing latency for other cores",
    },
    Probe {
        name: "clflushopt",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 23,
        os: OsNeeds::None,
        description: "Optimized cache line flush (CLFLUSHOPT), which allows multiple cache line flushes to execute in parallel, used in persistent memory code",
    },
    Probe {
        name: "clwb",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 24,
        os: OsNeeds::None,
        description: "Cache line write-back without eviction (CLWB), which writes dirty data to memory while keeping the line cached, used for persistent memory",
    },
    Probe {
        name: "cmpxchg16b",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 13,
        os: OsNeeds::Nothing,
        description: "16-byte compare and exchange (CMPXCHG16B), required by x86-64-v2 and used for lock-free 128-bit atomic operations",
    },
    Probe {
        name: "enqcmd",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 29,
        os: OsNeeds::None,
        description: "Enqueue commands (ENQCMD and ENQCMDS) to shared work queues, letting user-mode code submit work to accelerators such as Intel DSA",
    },
    Probe {
        name: "erms",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 9,
        os: OsNeeds::None,
        description: "Enhanced REP MOVSB and REP STOSB, which give fast memory copies and fills for larger blocks without hand-written SIMD loops",
    },
    Probe {
        name: "f16c",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 29,
        os: OsNeeds::Avx,
        description: "Half-precision float conversion instructions (VCVTPH2PS and VCVTPS2PH) between 16-bit and 32-bit floats on YMM registers",
    },
    Probe {
        name: "fma",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 12,
        os: OsNeeds::Avx,
        description: "Fused multiply-add (VFMADD and related) on 128-bit and 256-bit vectors, computing a*b+c with a single rounding step",
    },
    Probe {
        name: "fsgsbase",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 0,
        os: OsNeeds::None,
        description: "User-mode access to the FS and GS base registers (RDFSBASE, WRFSBASE, RDGSBASE, WRGSBASE), which speeds up thread-local storage switches",
    },
    Probe {
        name: "fsrm",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 4,
        os: OsNeeds::None,
        description: "Fast short REP MOVSB, which makes REP MOVSB efficient for small copies of only a few dozen bytes",
    },
    Probe {
        name: "fxsr",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 24,
        os: OsNeeds::None,
        description: "FXSAVE and FXRSTOR instructions, which save and restore the x87 FPU, MMX, and SSE state in a fixed-size area",
    },
    Probe {
        name: "gfni",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 8,
        os: OsNeeds::Sse,
        description: "Galois field arithmetic instructions (GF2P8MULB and related), used in AES-like ciphers, error-correcting codes, and checksums",
    },
    Probe {
        name: "hreset",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Eax,
        bit: 22,
        os: OsNeeds::None,
        description: "HRESET instruction for resetting history state in the CPU's branch predictor, used by the OS to isolate workloads from each other",
    },
    Probe {
        name: "hybrid",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 15,
        os: OsNeeds::None,
        description: "Hybrid CPU design flag indicating that the processor mixes core types, such as performance and efficiency cores",
    },
    Probe {
        name: "lzcnt",
        leaf: 0x8000_0001,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 5,
        os: OsNeeds::Nothing,
        description: "Leading zero count instruction (LZCNT), which counts the leading zero bits of a general-purpose register",
    },
    Probe {
        name: "md_clear",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 10,
        os: OsNeeds::None,
        description: "VERW-based buffer clearing support, used by the OS to mitigate speculative execution data leaks such as MDS",
    },
    Probe {
        name: "movbe",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 22,
        os: OsNeeds::Nothing,
        description: "Byte-swapping load and store instructions (MOVBE), required by x86-64-v3 and useful for parsing big-endian data formats",
    },
    Probe {
        name: "movdir64b",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 28,
        os: OsNeeds::None,
        description: "Direct 64-byte stores (MOVDIR64B) that write a full cache line to memory or a device without polluting the cache",
    },
    Probe {
        name: "movdiri",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 27,
        os: OsNeeds::None,
        description: "Direct 4-byte or 8-byte stores (MOVDIRI) that write to memory or a device while bypassing the cache",
    },
    Probe {
        name: "pclmulqdq",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 1,
        os: OsNeeds::Sse,
        description: "Carry-less multiplication (PCLMULQDQ), used by GCM authentication and CRC computation",
    },
    Probe {
        name: "pconfig",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 18,
        os: OsNeeds::None,
        description: "Platform configuration instruction (PCONFIG) for managing memory encryption keys, used by trusted execution environments",
    },
    Probe {
        name: "popcnt",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 23,
        os: OsNeeds::Nothing,
        description: "Population count instruction (POPCNT), which counts set bits in a general-purpose register",
    },
    Probe {
        name: "prefetchi",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Edx,
        bit: 14,
        os: OsNeeds::None,
        description: "Instruction cache prefetch hints (PREFETCHIT0 and PREFETCHIT1), which request that code lines be loaded into the instruction cache ahead of use",
    },
    Probe {
        name: "rdrand",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 30,
        os: OsNeeds::Nothing,
        description: "Hardware random number generator (RDRAND), which returns random values from an on-chip entropy source",
    },
    Probe {
        name: "rdseed",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 18,
        os: OsNeeds::Nothing,
        description: "Hardware entropy source (RDSEED) that returns raw entropy suitable for seeding software random number generators",
    },
    Probe {
        name: "serialize",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 14,
        os: OsNeeds::None,
        description: "SERIALIZE instruction, which drains the instruction pipeline without the cost of a serializing branch or fence",
    },
    Probe {
        name: "sha",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 29,
        os: OsNeeds::Sse,
        description: "SHA-1 and SHA-256 hardware acceleration (SHA1RNDS4, SHA256RNDS2, and related), operating on XMM registers",
    },
    Probe {
        name: "sha512",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Eax,
        bit: 0,
        os: OsNeeds::Avx,
        description: "SHA-512 hardware acceleration (VSHA512RNDS2 and related), operating on YMM registers",
    },
    Probe {
        name: "sm3",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Eax,
        bit: 1,
        os: OsNeeds::Avx,
        description: "SM3 hash acceleration from the Chinese national standard GB/T 32905, operating on YMM registers",
    },
    Probe {
        name: "sm4",
        leaf: 7,
        subleaf: 1,
        reg: Reg::Eax,
        bit: 2,
        os: OsNeeds::Avx,
        description: "SM4 block cipher acceleration from the Chinese national standard GB/T 32907, operating on YMM registers",
    },
    Probe {
        name: "smap",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 20,
        os: OsNeeds::None,
        description: "Supervisor mode access prevention, which stops the kernel from accidentally reading or writing user-space memory",
    },
    Probe {
        name: "smep",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ebx,
        bit: 7,
        os: OsNeeds::None,
        description: "Supervisor mode execution prevention, which stops the kernel from executing code located in user-space memory",
    },
    Probe {
        name: "sse",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 25,
        os: OsNeeds::Sse,
        description: "SSE single-precision float instructions on 128-bit XMM registers",
    },
    Probe {
        name: "sse2",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 26,
        os: OsNeeds::Sse,
        description: "128-bit SSE2 integer and double-precision float instructions, part of the x86-64 baseline",
    },
    Probe {
        name: "sse3",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 0,
        os: OsNeeds::Sse,
        description: "SSE3 horizontal add and subtract, complex arithmetic, and move-duplicate instructions",
    },
    Probe {
        name: "sse4.1",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 19,
        os: OsNeeds::Sse,
        description: "SSE4.1 blend, insert, extract, rounding, and integer min/max instructions on XMM registers",
    },
    Probe {
        name: "sse4.2",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 20,
        os: OsNeeds::Sse,
        description: "SSE4.2 string comparison and CRC32 instructions, which also add 64-bit integer comparisons on XMM registers",
    },
    Probe {
        name: "ssse3",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 9,
        os: OsNeeds::Sse,
        description: "Supplemental SSE3 byte shuffle, multiply-add, and sign and absolute value instructions on XMM registers",
    },
    Probe {
        name: "uintr",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Edx,
        bit: 5,
        os: OsNeeds::None,
        description: "User-level interrupt delivery, which lets user-mode code receive interrupts without a kernel round trip",
    },
    Probe {
        name: "vaes",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 9,
        os: OsNeeds::Avx,
        description: "Vector AES instructions that perform AES rounds on 256-bit YMM registers, processing two blocks at once",
    },
    Probe {
        name: "vpclmulqdq",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 10,
        os: OsNeeds::Avx,
        description: "Vector carry-less multiplication on 256-bit YMM registers, used to speed up GCM and CRC computation on multiple lanes",
    },
    Probe {
        name: "waitpkg",
        leaf: 7,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 5,
        os: OsNeeds::None,
        description: "User-mode wait instructions (UMONITOR, UMWAIT, TPAUSE) for low-power waiting without a kernel transition",
    },
    Probe {
        name: "xsave",
        leaf: 1,
        subleaf: 0,
        reg: Reg::Ecx,
        bit: 26,
        os: OsNeeds::None,
        description: "XSAVE and XRSTOR instructions for saving and restoring extended processor state such as AVX and AVX-512 registers",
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
        OsNeeds::Sse => true,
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
