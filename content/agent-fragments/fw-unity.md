# Unity 2022.3+ & UPM Package Standards (`GF071`, `GF080`–`GF081`)

## `.meta` Bijection, `.asmdef` DAG & Unity C#

- Maintain a strict `1:1` bijection between tracked Unity assets/folders and `<name>.meta` files with unique 32-character lowercase hex `guid` values (`UNITY-MISSING-META`, `UNITY-ORPHAN-META`, `UNITY-DUPLICATE-OR-INVALID-GUID`).
- Declare `rootNamespace` in every `.asmdef`, isolate `Editor/` scripts with `"includePlatforms": ["Editor"]`, keep `.asmdef` references acyclic (`GF071`), and guard any `using UnityEditor;` inside Runtime scripts with `#if UNITY_EDITOR` (`UNITY-EDITOR-LEAK-IN-RUNTIME`).
- Avoid `?.`/`??` on `UnityEngine.Object` (`UNITY-NULL-COALESCING-ON-OBJECT`), cache `GetComponent`/`Find*`/`Animator.StringToHash` outside `Update`/`FixedUpdate`/`LateUpdate` (`UNITY-EXPENSIVE-CALL-IN-HOT-LOOP`), use `.CompareTag("...")` (`UNITY-TAG-STRING-EQUALITY`), remove empty `Update()` callbacks (`UNITY-EMPTY-MESSAGE`), and pin local `file:../...` and Git `#tag`/`#commit` UPM dependencies (`UNITY-DEP-*`).
