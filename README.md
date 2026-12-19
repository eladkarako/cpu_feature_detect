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

</details>

<hr/>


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

<br/>
<hr/>

<img width="200" src="resources/logos/futurama_bender_cold.gif" />

<img width="200" src="resources/logos/futurama_bender_cpus.gif" />

<img width="200" src="resources/logos/futurama_bender_hydro_electric.gif" />

<hr/>

https://paypal.me/31adkarak0
