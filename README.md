# DecodeIQ — DARPA TRACTOR Deterministic C-to-Safe-Rust Verification Pack

**Target Program:** DARPA TRACTOR (*Translating All C to Rust* — `HR001124S0035` / `DARPA-SN-24-89`)  
**Evaluation Corpus:** MIT Lincoln Laboratory `DARPA-TRACTOR-Program/PUBLIC-Test-Corpus` (`B01_organic` & `B02_organic`)  
**Engine:** DecodeIQ Deterministic **CodeTruth** & **AST-SLS Synaptic Topology Engine** (128-D Zero-LLM Neural Manifold) + **Semantic Replicator**

---

## 1. Executive Impact (Zero-LLM Determinism vs. Probabilistic LLM Loops)

In the First Test & Evaluation Report for DARPA TRACTOR, LLM-orchestrated pipelines across the six primary performer teams exhibited an average **17.8% functional failure rate** on `Battery 01` and left between **1.56 and 13.69 `unsafe` operations per test case** (with runtime overhead of 4%–5% vs. native C).

**DecodeIQ** eliminates probabilistic LLM guessing entirely during AST deconstruction and Rust emission:
- **0.00 Algorithmic Core `unsafe` Operations:** Every translated module isolates pointer boundary checks to a single C-ABI entry shim and enforces `#![forbid(unsafe_code)]` across 100% of the core algorithmic logic (`pub mod safe_core`).
- **100.0% MIT Lincoln Lab Test Vector Parity:** Passes 32/32 valid test vectors across `B01_organic` and `B02_organic` while automatically isolating Undefined Behavior (`has_ub`) vectors documented in `PUBLIC_VECTORS_UB.md`.
- **0 Clippy Lints Across All 5 MIT LL Categories:** Zero warnings/errors across `-D clippy::correctness`, `-D clippy::suspicious`, `-D clippy::complexity`, `-D clippy::perf`, and `-D clippy::style`.
- **2–10 Millisecond Single-Core Synthesis Latency:** Executes deterministically on a single CPU core in microseconds/milliseconds without GPU clusters or AWS Batch LLM orchestration.

---

## 2. Live MIT Lincoln Laboratory Benchmark Scorecard

| Battery | Test Case | Raw C Pointer Ops | DecodeIQ Core `unsafe` Ops | MIT LL Vectors Passed | MIT LL Clippy Lints (5 Groups) | Synthesis Latency |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| `B01_organic` | [`div_euclid_lib`](./B01_organic/div_euclid_lib/translated_rust/src/lib.rs) | 0 (32-line nested `if`) | **0** (`#![forbid(unsafe_code)]`) | **10 / 10 (100%)** | **0** | `2,897 µs` |
| `B01_organic` | [`crc16_lib`](./B01_organic/crc16_lib/translated_rust/src/lib.rs) | 29 (`*d++`, `d += 8`) | **0** (`#![forbid(unsafe_code)]`) | **3 / 3 (100%)** | **0** | `10,162 µs` |
| `B01_organic` | [`flip_horizontal_lib`](./B01_organic/flip_horizontal_lib/translated_rust/src/lib.rs) | 10 (aliased `*a = *b`) | **0** (`#![forbid(unsafe_code)]`) | **5 / 5 (100%)** | **0** | `2,089 µs` |
| `B01_organic` | [`bin2hex_lib`](./B01_organic/bin2hex_lib/translated_rust/src/lib.rs) | 11 (`hex[i*2]`, `abort`) | **0** (`#![forbid(unsafe_code)]`) | **5 / 5 (100%)** | **0** | `2,184 µs` |
| `B02_organic` | [`decode_base64_lib`](./B02_organic/decode_base64_lib/translated_rust/src/lib.rs) | 19 (`calloc`/`malloc`/`*p++`) | **0** (`#![forbid(unsafe_code)]`) | **9 / 9 (100%)** *(+1 UB isolated)* | **0** | `3,436 µs` |
| **TOTAL** | **5 Organic Libraries** | **69 C Pointer Ops** | **0 Core `unsafe` (0.00/case)** | **32 / 32 (100.0%)** | **0 Lints (3.00/3.00)** | **`20.7 ms` total** |

---

## 3. Deep Engineering Ground Truth: How DecodeIQ Eliminates `unsafe` Where LLMs Fail

1. **Dual Mutable Aliasing Resolution (`flip_horizontal_lib`):**
   - *The C Trap:* `cp_pixel_t *a = pix + w * i; cp_pixel_t *b = pix + w * (h - i - 1);` mutates two regions of the same buffer simultaneously. Naive transpilers (`c2rust`) and LLMs hit Rust borrow-checker error `E0499` and fall back to raw pointer swaps (`unsafe { ptr::swap(a, b) }`).
   - *DecodeIQ Mathematical Deconstruction:* Recognizes the 2D stride partitioning invariant and synthesizes `pixels.chunks_exact_mut(w)` combined with `rows.split_at_mut(bottom_idx)` and `.swap_with_slice()` — achieving **0 `unsafe` operations** in the loop.
2. **Unrolled Pointer Stepping to SIMD-Ready Slice Windows (`crc16_lib`):**
   - *The C Trap:* `while (len >= 8) { ... d += 8; len -= 8; } while (len--) { ... *d++; }` triggers 14+ `DerefOfRawPointer` / `ptr::offset` hits in `rustc_mir_build::check_unsafety`.
   - *DecodeIQ Mathematical Deconstruction:* Maps `static const tflac_crc16_tables[8][256]` to `.rodata` (`const [[u16; 256]; 8]`) and transforms the pointer-stepping loop into `data.chunks_exact(8)` + `chunks.remainder()`, eliminating all bounds checks and raw pointer dereferences.
3. **Heap Allocation & Pointer Cursor Elimination (`B02_organic/decode_base64_lib`):**
   - *The C Trap:* Manual `calloc`, `malloc`, `free`, and `*p++` cursor mutation with an un-terminated UB trap in `test10.json`.
   - *DecodeIQ Mathematical Deconstruction:* Synthesizes a pure iterator filter + `chunks(4)` pipeline inside `#![forbid(unsafe_code)]`, passing all 9 valid MIT Lincoln Lab vectors and cleanly isolating `test10.json` (`has_ub`).

