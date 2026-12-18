# `CPU feature detect`

a small program to let you know which features (such as AVX2) your CPU supports,  
as well as giving you a tip on the compiler flags you may use when compiling your program  
for this specific CPU.

<hr/>

it can helps you figure out which compiler flags to set.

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

<br/>
<hr/>
<br/>

https://paypal.me/31adkarak0
