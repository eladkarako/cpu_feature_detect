<h1><img width="48" src="resources/logos/app.png" /> <code>CPU feature detect</code></h1>

a small program to let you know which features (such as AVX2) your CPU supports,  
as well as giving you a tip on the compiler flags you may use when compiling your program  
for this specific CPU.

it can helps you figure out which compiler flags to set.

<hr/>

### download - direct URLs

#### ![](resources/logos/windows.png) Windows
- [![](resources/logos/64.png)x86_64-pc-windows-msvc.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/x86_64-pc-windows-msvc.zip)
- [![](resources/logos/arm64.png)aarch64-pc-windows-msvc.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/aarch64-pc-windows-msvc.zip)
- [![](resources/logos/32.png)i686-pc-windows-msvc.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/i686-pc-windows-msvc.zip)

#### ![](resources/logos/android.png) Android (NDK `v30.0.16248370`, SDK `v21`)
- [![](resources/logos/arm64.png)aarch64-linux-android.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/aarch64-linux-android.zip)
- [![](resources/logos/arm7.png)armv7-linux-androideabi.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/armv7-linux-androideabi.zip)
- [![](resources/logos/64.png)x86_64-linux-android.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/x86_64-linux-android.zip)
- [![](resources/logos/32.png)i686-linux-android.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/i686-linux-android.zip)

#### ![](resources/logos/linux.png) Linux (gnu)
- [![](resources/logos/64.png)x86_64-unknown-linux-gnu.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/x86_64-unknown-linux-gnu.zip)
- [![](resources/logos/32.png)i686-unknown-linux-gnu.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/i686-unknown-linux-gnu.zip)
- [![](resources/logos/arm64.png)aarch64-unknown-linux-gnu.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/aarch64-unknown-linux-gnu.zip)
- [![](resources/logos/arm7.png)armv7-unknown-linux-gnueabi.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/armv7-unknown-linux-gnueabi.zip)
- [![](resources/logos/arm7.png)armv7-unknown-linux-gnueabihf.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/armv7-unknown-linux-gnueabihf.zip)

#### ![](resources/logos/linux.png) Linux (musl 💪) 
- [![](resources/logos/64.png)x86_64-unknown-linux-musl.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/x86_64-unknown-linux-musl.zip)
- [![](resources/logos/32.png)i686-unknown-linux-musl.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/i686-unknown-linux-musl.zip)
- [![](resources/logos/arm64.png)aarch64-unknown-linux-musl.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/aarch64-unknown-linux-musl.zip)
- [![](resources/logos/arm7.png)armv7-unknown-linux-musleabi.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/armv7-unknown-linux-musleabi.zip)
- [![](resources/logos/arm7.png)armv7-unknown-linux-musleabihf.zip](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/armv7-unknown-linux-musleabihf.zip)

### other
- [![](resources/logos/txt.png)changelog.txt](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/changelog.txt)
- [![](resources/logos/txt.png)version.txt](https://github.com/eladkarako/cpu_feature_detect/releases/latest/download/version.txt)



<hr/>

instruction-set extensions.  
extra CPU instructions that software can use.  
AVX2 is one family of `SIMD` instructions (single instruction, multiple data),  
that lets one operation work on several values in parallel.

<hr/>

on windows you can use `powershell` for that.

```cmd
pwsh.exe -NoProfile -NonInteractive -Command "(Add-Type -MemberDefinition '[DllImport(\"kernel32.dll\")] public static extern bool IsProcessorFeaturePresent(int ProcessorFeature);' -Name Kernel32 -Namespace Win32 -PassThru)::IsProcessorFeaturePresent(40)"
```

rust has macros. by they are quirky, for example the `is_x86_feature_detected!` macro doesn't accept `sse2` on some toolchains, SSE2 is part of the x86-64 baseline, so the compiler enables it for every build and there is no runtime check to make. I've replaced those calls with simpler direct CPUID check using `core::arch`, which works on any recent Rust version. it also checks whether the OS has enabled AVX state (which the macro does for you).

<hr/>

for CPU-only AI inference,  
AVX2 helps most with the repeated matrix multiplications  
and dot products inside neural networks,  
it can process several numbers per instruction,  
so an optimized AI runtime can do substantially more work per CPU cycle  
than a scalar-only implementation.

it doesn't automatically make every model faster,  
the software must use AVX2 kernels, and memory bandwidth, CPU core count,  
model size, and quantization often matter just as much.

if you plan on building program for newer devices,  
especially if it needs to work with A.I. and matrix multiplications,  
it is worth optimizing it to modern CPUs,  
or even build for several CPUs and allow your users to download the ones that fits their CPU most.  

<hr/>

# 🍃🍂🥬🍁🍀

correctness - to be cleared I've checked the bit positions against published `CPUID` references. The ones I could confirm include:

- Leaf 1: `sse3` (ECX 0), `ssse3` (ECX 9), `sse4.1` (ECX 19), `sse4.2` (ECX 20), `avx` (ECX 28), `xsave` (ECX 26), `rdrand` (ECX 30), `movbe` (ECX 22), `popcnt` (ECX 23), `f16c` (ECX 29), `cmpxchg16b` (ECX 13), `sse` (EDX 25), and `sse2` (EDX 26) are all correct.

- Leaf 7, subleaf 0: `bmi1` (EBX 3), `bmi2` (EBX 8), `avx2` (EBX 5), `avx512f` (EBX 16), `avx512dq` (EBX 17), `avx512cd` (EBX 28), `avx512bw` (EBX 30), `avx512vl` (EBX 31), `avx512ifma` (EBX 21), `clflushopt` (EBX 23), `clwb` (EBX 24), `sha` (EBX 29), `smep` (EBX 7), `smap` (EBX 20), `erms` (EBX 9), `rdseed` (EBX 18), `md_clear` (EDX 10), `serialize` (EDX 14), `pconfig` (EDX 18), `hybrid` (EDX 15), `fsrm` (EDX 4), `enqcmd` (ECX 29), `movdir64b` (ECX 28), `movdiri` (ECX 27), and `cldemote` (ECX 25) are correct.

- Leaf 7, subleaf 1: `avx_vnni` (EAX 4), `avx512_bf16` (EAX 5), `avx_ifma` (EAX 23), `hreset` (EAX 22), `sha512` (EAX 0), `sm3` (EAX 1), `sm4` (EAX 2), `avx_ne_convert` (EDX 5), `avx_vnni_int8` (EDX 4), `avx_vnni_int16` (EDX 10), and `prefetchi` (EDX 14) are correct.

I didn't see the exact bit numbers for a few probes in the search results (for example `avx512_bitalg`, `avx512_vbmi2`, `avx512_vnni`, `avx512_vpopcntdq`, `gfni`, `uintr`, and `waitpkg`). They match the standard layout as I know it, but they're worth a quick check against the Intel SDM if you want full certainty.

<hr/>

## here is what I get when I run this on Lenovo IdeaPad3 Intel5

you'll get matching content on screen and in `cpu_report.txt` file generated where the binary is in.  

first full report (yes/no), each has feature description,  
then what rust sees as a CPU feature (slightly different syntax),  
then few suggestions for compiler flags you can add to your program  
(which you add in a new file under `.cargo/config.toml`, see this project for a hint for the syntax).
you can copy paste it to https://duct.ai if you want it to explain it to you,  

this is what I got for my `QuadCore Intel Core i5-1135G7` (`Tiger Lake-UP3`)
you can compare it with the output of a very decent program named `AIDA64` (Windows OS) for the instruction set (`CPUID`).

```txt
cpu_feature_detect report
Target: x86_64-windows

Runtime detection (CPUID and XGETBV):
  adx          yes  Multi-precision add-with-carry instructions (ADCX and ADOX), which let two carry chains run in parallel for big-number arithmetic
  aes          yes  AES encryption and decryption round instructions (AESENC, AESDEC and related), which operate on 128-bit XMM registers
  avx          yes  256-bit AVX floating-point instructions using the YMM registers, which the OS must enable through XSAVE state management
  avx2         yes  256-bit integer SIMD instructions extending most integer operations to YMM registers
  avx512_bf16  no   AVX-512 bfloat16 instructions for vector dot products and conversions, aimed at machine learning inference and training
  avx512_bitalg yes  AVX-512 bit manipulation instructions, including per-byte and per-word population count and bit shuffle operations
  avx512_fp16  no   AVX-512 half-precision (FP16) floating-point arithmetic for 512-bit and shorter vectors
  avx512_ifma  yes  AVX-512 integer fused multiply-add on 52-bit precision lanes, used in big-integer and cryptographic arithmetic
  avx512_vbmi  yes  AVX-512 vector byte manipulation instructions for arbitrary byte-level permutation across full registers
  avx512_vbmi2 yes  AVX-512 byte and word compress and expand instructions, which pack or spread selected elements under a mask
  avx512_vnni  yes  AVX-512 vector neural network instructions for fused 8-bit and 16-bit integer multiply-accumulate, used in quantized inference
  avx512_vp2intersect yes  AVX-512 vector pair intersection, which computes the matching elements of two integer vectors in a single instruction
  avx512_vpopcntdq yes  AVX-512 vector population count on 32-bit and 64-bit lanes, counting set bits in each element in parallel
  avx512bw     yes  AVX-512 byte and word instructions, extending integer operations on 8-bit and 16-bit elements to 512-bit vectors
  avx512cd     yes  AVX-512 conflict detection instructions, which find duplicate indices within a vector so scatter-update loops can be vectorized safely
  avx512dq     yes  AVX-512 doubleword and quadword instructions, adding 32-bit and 64-bit integer conversions and floating-point operations
  avx512f      yes  AVX-512 foundation instructions, the base 512-bit SIMD extension that all other AVX-512 subsets build on
  avx512vl     yes  AVX-512 vector length extensions, allowing the other AVX-512 subsets to be used on 128-bit and 256-bit operands
  avx_ifma     no   AVX-VEX 256-bit integer fused multiply-add on 52-bit precision lanes, the YMM counterpart of AVX-512 IFMA
  avx_ne_convert no   Conversions from bfloat16 and FP16 to FP32 that do not raise floating-point exceptions, useful for ML data pipelines
  avx_vnni     no   256-bit AVX-VNNI vector neural network instructions, VEX-encoded fused integer multiply-accumulate on YMM registers
  avx_vnni_int16 no   AVX-VNNI-INT16 instructions for signed and unsigned 16-bit integer dot products on YMM registers
  avx_vnni_int8 no   AVX-VNNI-INT8 instructions for mixed signed and unsigned 8-bit integer dot products on YMM registers
  bmi1         yes  Bit manipulation instructions 1 (ANDN, BEXTR, BLSI, BLSMSK, BLSR, TZCNT), operating on general-purpose registers
  bmi2         yes  Bit manipulation instructions 2 (BZHI, MULX, PDEP, PEXT, RORX, SARX, SHLX, SHRX), operating on general-purpose registers
  cldemote     no   Cache line demotion hint that moves a line from private caches to a shared cache level, reducing latency for other cores
  clflushopt   yes  Optimized cache line flush (CLFLUSHOPT), which allows multiple cache line flushes to execute in parallel, used in persistent memory code
  clwb         yes  Cache line write-back without eviction (CLWB), which writes dirty data to memory while keeping the line cached, used for persistent memory
  cmpxchg16b   yes  16-byte compare and exchange (CMPXCHG16B), required by x86-64-v2 and used for lock-free 128-bit atomic operations
  enqcmd       no   Enqueue commands (ENQCMD and ENQCMDS) to shared work queues, letting user-mode code submit work to accelerators such as Intel DSA
  erms         yes  Enhanced REP MOVSB and REP STOSB, which give fast memory copies and fills for larger blocks without hand-written SIMD loops
  f16c         yes  Half-precision float conversion instructions (VCVTPH2PS and VCVTPS2PH) between 16-bit and 32-bit floats on YMM registers
  fma          yes  Fused multiply-add (VFMADD and related) on 128-bit and 256-bit vectors, computing a*b+c with a single rounding step
  fsgsbase     yes  User-mode access to the FS and GS base registers (RDFSBASE, WRFSBASE, RDGSBASE, WRGSBASE), which speeds up thread-local storage switches
  fsrm         yes  Fast short REP MOVSB, which makes REP MOVSB efficient for small copies of only a few dozen bytes
  fxsr         yes  FXSAVE and FXRSTOR instructions, which save and restore the x87 FPU, MMX, and SSE state in a fixed-size area
  gfni         yes  Galois field arithmetic instructions (GF2P8MULB and related), used in AES-like ciphers, error-correcting codes, and checksums
  hreset       no   HRESET instruction for resetting history state in the CPU's branch predictor, used by the OS to isolate workloads from each other
  hybrid       no   Hybrid CPU design flag indicating that the processor mixes core types, such as performance and efficiency cores
  lzcnt        yes  Leading zero count instruction (LZCNT), which counts the leading zero bits of a general-purpose register
  md_clear     yes  VERW-based buffer clearing support, used by the OS to mitigate speculative execution data leaks such as MDS
  movbe        yes  Byte-swapping load and store instructions (MOVBE), required by x86-64-v3 and useful for parsing big-endian data formats
  movdir64b    yes  Direct 64-byte stores (MOVDIR64B) that write a full cache line to memory or a device without polluting the cache
  movdiri      yes  Direct 4-byte or 8-byte stores (MOVDIRI) that write to memory or a device while bypassing the cache
  pclmulqdq    yes  Carry-less multiplication (PCLMULQDQ), used by GCM authentication and CRC computation
  pconfig      no   Platform configuration instruction (PCONFIG) for managing memory encryption keys, used by trusted execution environments
  popcnt       yes  Population count instruction (POPCNT), which counts set bits in a general-purpose register
  prefetchi    no   Instruction cache prefetch hints (PREFETCHIT0 and PREFETCHIT1), which request that code lines be loaded into the instruction cache ahead of use
  rdrand       yes  Hardware random number generator (RDRAND), which returns random values from an on-chip entropy source
  rdseed       yes  Hardware entropy source (RDSEED) that returns raw entropy suitable for seeding software random number generators
  serialize    no   SERIALIZE instruction, which drains the instruction pipeline without the cost of a serializing branch or fence
  sha          yes  SHA-1 and SHA-256 hardware acceleration (SHA1RNDS4, SHA256RNDS2, and related), operating on XMM registers
  sha512       no   SHA-512 hardware acceleration (VSHA512RNDS2 and related), operating on YMM registers
  sm3          no   SM3 hash acceleration from the Chinese national standard GB/T 32905, operating on YMM registers
  sm4          no   SM4 block cipher acceleration from the Chinese national standard GB/T 32907, operating on YMM registers
  smap         yes  Supervisor mode access prevention, which stops the kernel from accidentally reading or writing user-space memory
  smep         yes  Supervisor mode execution prevention, which stops the kernel from executing code located in user-space memory
  sse          yes  SSE single-precision float instructions on 128-bit XMM registers
  sse2         yes  128-bit SSE2 integer and double-precision float instructions, part of the x86-64 baseline
  sse3         yes  SSE3 horizontal add and subtract, complex arithmetic, and move-duplicate instructions
  sse4.1       yes  SSE4.1 blend, insert, extract, rounding, and integer min/max instructions on XMM registers
  sse4.2       yes  SSE4.2 string comparison and CRC32 instructions, which also add 64-bit integer comparisons on XMM registers
  ssse3        yes  Supplemental SSE3 byte shuffle, multiply-add, and sign and absolute value instructions on XMM registers
  uintr        no   User-level interrupt delivery, which lets user-mode code receive interrupts without a kernel round trip
  vaes         yes  Vector AES instructions that perform AES rounds on 256-bit YMM registers, processing two blocks at once
  vpclmulqdq   yes  Vector carry-less multiplication on 256-bit YMM registers, used to speed up GCM and CRC computation on multiple lanes
  waitpkg      no   User-mode wait instructions (UMONITOR, UMWAIT, TPAUSE) for low-power waiting without a kernel transition
  xsave        yes  XSAVE and XRSTOR instructions for saving and restoring extended processor state such as AVX and AVX-512 registers

Compiler target features (rustc --print target-features):
  Features supported by rustc for this target:
      adx                             - Support ADX instructions.
      aes                             - Enable AES instructions.
      amx-avx512                      - Support AMX-AVX512 instructions.
      amx-bf16                        - Support AMX-BF16 instructions.
      amx-complex                     - Support AMX-COMPLEX instructions.
      amx-fp16                        - Support AMX amx-fp16 instructions.
      amx-fp8                         - Support AMX-FP8 instructions.
      amx-int8                        - Support AMX-INT8 instructions.
      amx-movrs                       - Support AMX-MOVRS instructions.
      amx-tile                        - Support AMX-TILE instructions.
      apxf                            - Support extended general purpose register.
      avx                             - Enable AVX instructions.
      avx10.1                         - Support AVX10.1 instruction.
      avx10.2                         - Support AVX10.2 instruction.
      avx2                            - Enable AVX2 instructions.
      avx512bf16                      - Support bfloat16 floating point.
      avx512bitalg                    - Enable AVX-512 Bit Algorithms.
      avx512bw                        - Enable AVX-512 Byte and Word Instructions.
      avx512cd                        - Enable AVX-512 Conflict Detection Instructions.
      avx512dq                        - Enable AVX-512 Doubleword and Quadword Instructions.
      avx512f                         - Enable AVX-512 instructions.
      avx512fp16                      - Support 16-bit floating point.
      avx512ifma                      - Enable AVX-512 Integer Fused Multiple-Add.
      avx512vbmi                      - Enable AVX-512 Vector Byte Manipulation Instructions.
      avx512vbmi2                     - Enable AVX-512 further Vector Byte Manipulation Instructions.
      avx512vl                        - Enable AVX-512 Vector Length eXtensions.
      avx512vnni                      - Enable AVX-512 Vector Neural Network Instructions.
      avx512vp2intersect              - Enable AVX-512 vp2intersect.
      avx512vpopcntdq                 - Enable AVX-512 Population Count Instructions.
      avxifma                         - Enable AVX-IFMA.
      avxneconvert                    - Support AVX-NE-CONVERT instructions.
      avxvnni                         - Support AVX_VNNI encoding.
      avxvnniint16                    - Enable AVX-VNNI-INT16.
      avxvnniint8                     - Enable AVX-VNNI-INT8.
      bmi1                            - Support BMI instructions.
      bmi2                            - Support BMI2 instructions.
      clflushopt                      - Flush A Cache Line Optimized.
      cmpxchg16b                      - 64-bit with cmpxchg16b (this is true for most x86-64 chips, but not the first AMD chips).
      crt-static                      - Enables C Run-time Libraries to be statically linked.
      ermsb                           - REP MOVS/STOS are fast.
      f16c                            - Support 16-bit floating point conversion instructions.
      fma                             - Enable three-operand fused multiple-add.
      fma4                            - Enable four-operand fused multiple-add.
      fxsr                            - Support fxsave/fxrestore instructions.
      gfni                            - Enable Galois Field Arithmetic Instructions.
      kl                              - Support Key Locker kl Instructions.
      lahfsahf                        - Support LAHF and SAHF instructions in 64-bit mode.
      lzcnt                           - Support LZCNT instruction.
      movbe                           - Support MOVBE instruction.
      movrs                           - Enable MOVRS.
      pclmulqdq                       - Enable packed carry-less multiplication instructions.
      popcnt                          - Support POPCNT instruction.
      prfchw                          - Support PRFCHW instructions.
      rdrand                          - Support RDRAND instruction.
      rdseed                          - Support RDSEED instruction.
      rtm                             - Support RTM instructions.
      sha                             - Enable SHA instructions.
      sha512                          - Support SHA512 instructions.
      sm3                             - Support SM3 instructions.
      sm4                             - Support SM4 instructions.
      sse                             - Enable SSE instructions.
      sse2                            - Enable SSE2 instructions.
      sse3                            - Enable SSE3 instructions.
      sse4.1                          - Enable SSE 4.1 instructions.
      sse4.2                          - Enable SSE 4.2 instructions.
      sse4a                           - Support SSE 4a instructions.
      ssse3                           - Enable SSSE3 instructions.
      tbm                             - Enable TBM instructions.
      vaes                            - Promote selected AES instructions to AVX512/AVX registers.
      vpclmulqdq                      - Enable vpclmulqdq instructions.
      widekl                          - Support Key Locker wide Instructions.
      x87                             - Enable X87 float instructions.
      xop                             - Enable XOP instructions.
      xsave                           - Support xsave instructions.
      xsavec                          - Support xsavec instructions.
      xsaveopt                        - Support xsaveopt instructions.
      xsaves                          - Support xsaves instructions.
  
  Code-generation features supported by LLVM for this target:
      16bit-mode                      - 16-bit mode (i8086).
      32bit-mode                      - 32-bit mode (80386).
      64bit                           - Support 64-bit instructions.
      64bit-mode                      - 64-bit mode (x86_64).
      allow-light-256-bit             - Enable generation of 256-bit load/stores even if we prefer 128-bit.
      avx10.1-512                     - Support AVX10.1 instruction.
      avx10.2-512                     - Support AVX10.2 instruction.
      avx512bmm                       - Enable AVX512 Bit Matrix Multiply.
      branch-hint                     - Target has branch hint feature.
      branchfusion                    - CMP/TEST can be fused with conditional branches.
      ccmp                            - Support conditional cmp & test instructions.
      cf                              - Support conditional faulting.
      cldemote                        - Enable Cache Line Demote.
      clwb                            - Cache Line Write Back.
      clzero                          - Enable Cache Line Zero.
      cmov                            - Enable conditional move instructions.
      cmpccxadd                       - Support CMPCCXADD instructions.
      crc32                           - Enable SSE 4.2 CRC32 instruction (used when SSE4.2 is supported but function is GPR only).
      cx8                             - Support CMPXCHG8B instructions.
      enqcmd                          - Has ENQCMD instructions.
      evex512                         - Support ZMM and 64-bit mask instructions.
      false-deps-bls                  - BLSR/BLSI/BLSMSK have a false dependency on dest register.
      false-deps-compress             - V[P]COMPRESSPD/PS/Q/D/W/B with zero-masking has a false dependency on dest register.
      false-deps-expand               - V[P]EXPANDPD/PS/Q/D/W/B with zero-masking has a false dependency on dest register.
      false-deps-getmant              - VGETMANTSS/SD/SH and VGETMANDPS/PD(memory version) has a false dependency on dest register.
      false-deps-lzcnt                - LZCNT has a false dependency on dest register.
      false-deps-mulc                 - VF[C]MULCPH/SH has a false dependency on dest register.
      false-deps-mullq                - VPMULLQ has a false dependency on dest register.
      false-deps-perm                 - VPERMD/Q/PS/PD has a false dependency on dest register.
      false-deps-popcnt               - POPCNT has a false dependency on dest register.
      false-deps-range                - VRANGEPD/PS/SD/SS has a false dependency on dest register.
      false-deps-tzcnt                - TZCNT has a false dependency on dest register.
      fast-11bytenop                  - Target can quickly decode up to 11 byte NOPs.
      fast-15bytenop                  - Target can quickly decode up to 15 byte NOPs.
      fast-7bytenop                   - Target can quickly decode up to 7 byte NOPs.
      fast-bextr                      - Indicates that the BEXTR instruction is implemented as a single uop with good throughput.
      fast-dpwssd                     - Prefer vpdpwssd instruction over vpmaddwd+vpaddd instruction sequence.
      fast-gather                     - Indicates if gather is reasonably fast (this is true for Skylake client and all AVX-512 CPUs).
      fast-hops                       - Prefer horizontal vector math instructions (haddp, phsub, etc.) over normal vector instructions with shuffles.
      fast-imm16                      - Prefer a i16 instruction with i16 immediate over extension to i32.
      fast-lzcnt                      - LZCNT instructions are as fast as most simple integer ops.
      fast-movbe                      - Prefer a movbe over a single-use load + bswap / single-use bswap + store.
      fast-scalar-fsqrt               - Scalar SQRT is fast (disable Newton-Raphson).
      fast-scalar-shift-masks         - Prefer a left/right scalar logical shift pair over a shift+and pair.
      fast-shld-rotate                - SHLD can be used as a faster rotate.
      fast-variable-crosslane-shuffle - Cross-lane shuffles with variable masks are fast.
      fast-variable-perlane-shuffle   - Per-lane shuffles with variable masks are fast.
      fast-vector-fsqrt               - Vector SQRT is fast (disable Newton-Raphson).
      fast-vector-shift-masks         - Prefer a left/right vector logical shift pair over a shift+and pair.
      faster-shift-than-shuffle       - Shifts are faster (or as fast) as shuffle.
      fsgsbase                        - Support FS/GS Base instructions.
      fsrm                            - REP MOVSB of short lengths is faster.
      harden-sls-ijmp                 - Harden against straight line speculation across indirect JMP instructions..
      harden-sls-ret                  - Harden against straight line speculation across RET instructions..
      hreset                          - Has hreset instruction.
      idivl-to-divb                   - Use 8-bit divide for positive values less than 256.
      idivq-to-divl                   - Use 32-bit divide for positive values less than 2^32.
      inline-asm-use-gpr32            - Enable use of GPR32 in inline assembly for APX.
      invpcid                         - Invalidate Process-Context Identifier.
      jmpabs                          - Support 64-bit absolute JMP.
      lea-sp                          - Use LEA for adjusting the stack pointer (this is an optimization for Intel Atom processors).
      lea-uses-ag                     - LEA instruction needs inputs at AG stage.
      lvi-cfi                         - Prevent indirect calls/branches from using a memory operand, and precede all indirect calls/branches from a register with an LFENCE instruction to serialize control flow. Also decompose RET instructions into a POP+LFENCE+JMP sequence..
      lvi-load-hardening              - Insert LFENCE instructions to prevent data speculatively injected into loads from being used maliciously..
      lwp                             - Enable LWP instructions.
      macrofusion                     - Various instructions can be fused with conditional branches.
      mmx                             - Enable MMX instructions.
      movdir64b                       - Support movdir64b instruction (direct store 64 bytes).
      movdiri                         - Support movdiri instruction (direct store integer).
      mwaitx                          - Enable MONITORX/MWAITX timer functionality.
      ndd                             - Support non-destructive destination.
      nf                              - Support status flags update suppression.
      no-bypass-delay                 - Has no bypass delay when using the 'wrong' domain.
      no-bypass-delay-blend           - Has no bypass delay when using the 'wrong' blend type.
      no-bypass-delay-mov             - Has no bypass delay when using the 'wrong' mov type.
      no-bypass-delay-shuffle         - Has no bypass delay when using the 'wrong' shuffle type.
      nopl                            - Enable NOPL instruction (generally pentium pro+).
      pad-short-functions             - Pad short functions (to prevent a stall when returning too early).
      pconfig                         - platform configuration instruction.
      pku                             - Enable protection keys.
      ppx                             - Support Push-Pop Acceleration.
      prefer-128-bit                  - Prefer 128-bit AVX instructions.
      prefer-256-bit                  - Prefer 256-bit AVX instructions.
      prefer-legacy-setcc             - Prefer to emit legacy SetCC..
      prefer-mask-registers           - Prefer AVX512 mask registers over PTEST/MOVMSK.
      prefer-movmsk-over-vtest        - Prefer movmsk over vtest instruction.
      prefer-ndd-mem                  - Prefer NDD memory addressing.
      prefer-no-gather                - Prefer no gather instructions.
      prefer-no-scatter               - Prefer no scatter instructions.
      prefetchi                       - Prefetch instruction with T0 or T1 Hint.
      ptwrite                         - Support ptwrite instruction.
      push2pop2                       - Support PUSH2/POP2 instructions.
      raoint                          - Support RAO-INT instructions.
      rdpid                           - Support RDPID instructions.
      rdpru                           - Support RDPRU instructions.
      reserve-edi                     - Reserve EDI, making it unavailable as a GPR.
      reserve-r10                     - Reserve R10, making it unavailable as a GPR.
      reserve-r11                     - Reserve R11, making it unavailable as a GPR.
      reserve-r12                     - Reserve R12, making it unavailable as a GPR.
      reserve-r13                     - Reserve R13, making it unavailable as a GPR.
      reserve-r14                     - Reserve R14, making it unavailable as a GPR.
      reserve-r15                     - Reserve R15, making it unavailable as a GPR.
      reserve-r16                     - Reserve R16, making it unavailable as a GPR.
      reserve-r17                     - Reserve R17, making it unavailable as a GPR.
      reserve-r18                     - Reserve R18, making it unavailable as a GPR.
      reserve-r19                     - Reserve R19, making it unavailable as a GPR.
      reserve-r20                     - Reserve R20, making it unavailable as a GPR.
      reserve-r21                     - Reserve R21, making it unavailable as a GPR.
      reserve-r22                     - Reserve R22, making it unavailable as a GPR.
      reserve-r23                     - Reserve R23, making it unavailable as a GPR.
      reserve-r24                     - Reserve R24, making it unavailable as a GPR.
      reserve-r25                     - Reserve R25, making it unavailable as a GPR.
      reserve-r26                     - Reserve R26, making it unavailable as a GPR.
      reserve-r27                     - Reserve R27, making it unavailable as a GPR.
      reserve-r28                     - Reserve R28, making it unavailable as a GPR.
      reserve-r29                     - Reserve R29, making it unavailable as a GPR.
      reserve-r30                     - Reserve R30, making it unavailable as a GPR.
      reserve-r31                     - Reserve R31, making it unavailable as a GPR.
      reserve-r8                      - Reserve R8, making it unavailable as a GPR.
      reserve-r9                      - Reserve R9, making it unavailable as a GPR.
      retpoline                       - Remove speculation of indirect branches from the generated code, either by avoiding them entirely or lowering them with a speculation blocking construct.
      retpoline-external-thunk        - When lowering an indirect call or branch using a `retpoline`, rely on the specified user provided thunk rather than emitting one ourselves. Only has effect when combined with some other retpoline feature.
      retpoline-indirect-branches     - Remove speculation of indirect branches from the generated code.
      retpoline-indirect-calls        - Remove speculation of indirect calls from the generated code.
      sbb-dep-breaking                - SBB with same register has no source dependency.
      serialize                       - Has serialize instruction.
      seses                           - Prevent speculative execution side channel timing attacks by inserting a speculation barrier before memory reads, memory writes, and conditional branches. Implies LVI Control Flow integrity..
      sgx                             - Enable Software Guard Extensions.
      shstk                           - Support CET Shadow-Stack instructions.
      slow-3ops-lea                   - LEA instruction with 3 ops or certain registers is slow.
      slow-incdec                     - INC and DEC instructions are slower than ADD and SUB.
      slow-indirect-call              - Indirect calls from memory are slow.
      slow-lea                        - LEA instruction with certain arguments is slow.
      slow-pmaddwd                    - PMADDWD is slower than PMULLD.
      slow-pmulld                     - PMULLD instruction is slow (compared to PMULLW/PMULHW and PMULUDQ).
      slow-pmullq                     - PMULLQ instruction is slow.
      slow-shld                       - SHLD instruction is slow.
      slow-two-mem-ops                - Two memory operand instructions are slow.
      slow-unaligned-mem-16           - Slow unaligned 16-byte memory access.
      slow-unaligned-mem-32           - Slow unaligned 32-byte memory access.
      soft-float                      - Use software floating point features.
      sse-unaligned-mem               - Allow unaligned memory operands with SSE instructions (this may require setting a configuration bit in the processor).
      tagged-globals                  - Use an instruction sequence for taking the address of a global that allows a memory tag in the upper address bits..
      tsxldtrk                        - Support TSXLDTRK instructions.
      tuning-fast-imm-vector-shift    - Vector shifts are fast (2/cycle) as opposed to slow (1/cycle).
      uintr                           - Has UINTR Instructions.
      use-glm-div-sqrt-costs          - Use Goldmont specific floating point div/sqrt costs.
      use-slm-arith-costs             - Use Silvermont specific arithmetic costs.
      usermsr                         - Support USERMSR instructions.
      vzeroupper                      - Should insert vzeroupper instructions.
      waitpkg                         - Wait and pause enhancements.
      wbnoinvd                        - Write Back No Invalidate.
      x32                             - 64-bit with ILP32 programming model (e.g. x32 ABI).
      zu                              - Support zero-upper SETcc/IMUL.
  
  Use +feature to enable a feature, or -feature to disable it.
  For example, rustc -C target-cpu=mycpu -C target-feature=+feature1,-feature2
  
  Code-generation features cannot be used in cfg or #[target_feature],
  and may be renamed or removed in a future version of LLVM or rustc.
  

Suggested rustflags:
  Highest level: x86-64-v4
  Add to .cargo/config.toml:
    [build]
    rustflags = ["-C", "target-cpu=x86-64-v4"]
  To enable only AVX2 instead:
    rustflags = ["-C", "target-feature=+avx2"]

Note: the level check covers only the features listed in this report. Use a lower level if the compiler reports a missing feature.
```

<br/>
<hr/>

<img src="resources/logos/futurama_bender_cold.gif" />

<img src="resources/logos/futurama_bender_cpus.gif" />

<img src="resources/logos/futurama_bender_hydro_electric.gif" />

<hr/>

https://paypal.me/31adkarak0
