# VRChat SDK3, VPM & UdonSharp Guardrails (`GF080`–`GF081`)

## UdonSharp VM & VPM Manifest Integrity

- Match every public `UdonSharpBehaviour` class name identically to its `.cs` filename (`UDON-CLASS-FILE-MISMATCH`) and annotate every concrete behaviour with `[UdonBehaviourSyncMode(BehaviourSyncMode.*)]` (`UDON-MISSING-SYNC-MODE`).
- Avoid C# constructs rejected by the Udon VM (`try`/`catch`/`finally`/`throw`, `async`/`await`, `System.Linq`, `List<T>`, `Dictionary<K,V>`, `HashSet<T>`); use typed arrays `T[]` or `VRC.SDK3.Data.DataList`/`DataDictionary` (`UDON-FORBIDDEN-CSHARP-CONSTRUCT`).
- Guard `[UdonSynced]` mutations with `Networking.IsOwner`/`Networking.SetOwner` and call `RequestSerialization()` in `BehaviourSyncMode.Manual` (`UDON-SYNCED-WITHOUT-SERIALIZATION-OR-OWNER`).
- Keep `Packages/vpm-manifest.json` `dependencies` and `locked` reconciled (`UNITY-DEP-VERSION-DRIFT-OR-CYCLE`).
