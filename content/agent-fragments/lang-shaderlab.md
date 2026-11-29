# ShaderLab & HLSL VR Standards (`GF080`)

## Block Integrity, Includes & Single-Pass Instanced Stereo

- Keep `{}` braces, `CGPROGRAM`..`ENDCG`, `HLSLPROGRAM`..`ENDHLSL`, and `#if`..`#endif` strictly balanced (`SHADER-UNBALANCED-BLOCK`) and ensure local `#include` targets exist (`SHADER-BROKEN-INCLUDE`).
- Include Single-Pass Instanced stereo macros (`UNITY_VERTEX_INPUT_INSTANCE_ID`, `UNITY_VERTEX_OUTPUT_STEREO`, `UNITY_INITIALIZE_VERTEX_OUTPUT_STEREO`) in every VRChat vertex shader (`SHADER-VR-MISSING-SINGLE-PASS-INSTANCED`).
- Always name `GrabPass { "_SharedGrabTex" }` and prefer `#pragma shader_feature_local` over global `#pragma multi_compile` (`SHADER-UNNAMED-GRABPASS-OR-KEYWORD-BLOAT`).
