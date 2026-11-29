//! Deterministic Unity 2022.3+, `VRChat` (`VPM`/`SDK3`/`UdonSharp`), `ShaderLab`/HLSL, and
//! 3D Asset Pack (`--archetype 3d`, `--framework upm|unity|vrchat`, `--link`) templates.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use gf_core::{FrameworkId, LanguageId, ProjectContext, WorkspaceArchetype};
use gf_parsers::langs::unity::parse_unity_manifest_json;

const GITATTRIBUTES_3D: &str = "* text=auto eol=lf\n*.mat merge=unityyamlmerge eol=lf\n*.anim merge=unityyamlmerge eol=lf\n*.unity merge=unityyamlmerge eol=lf\n*.prefab merge=unityyamlmerge eol=lf\n*.asset merge=unityyamlmerge eol=lf\n*.controller merge=unityyamlmerge eol=lf\n*.meta text eol=lf\n*.cs text diff=csharp eol=lf\n*.shader text eol=lf\n*.cginc text eol=lf\n*.hlsl text eol=lf\n*.json text eol=lf\n*.blend filter=lfs diff=lfs merge=lfs -text\n*.fbx filter=lfs diff=lfs merge=lfs -text\n*.glb filter=lfs diff=lfs merge=lfs -text\n*.psd filter=lfs diff=lfs merge=lfs -text\n*.kra filter=lfs diff=lfs merge=lfs -text\n*.spp filter=lfs diff=lfs merge=lfs -text\n*.tga filter=lfs diff=lfs merge=lfs -text\n*.exr filter=lfs diff=lfs merge=lfs -text\n*.hdr filter=lfs diff=lfs merge=lfs -text\n*.tif filter=lfs diff=lfs merge=lfs -text\n*.tiff filter=lfs diff=lfs merge=lfs -text\n*.wav filter=lfs diff=lfs merge=lfs -text\n*.ogg filter=lfs diff=lfs merge=lfs -text\n*.mp4 filter=lfs diff=lfs merge=lfs -text\n*.unitypackage filter=lfs diff=lfs merge=lfs -text\n";

const STEREO_UNLIT_SHADER: &str = "Shader \"Custom/StereoUnlit\"\n{\n    Properties { _Color (\"Base Color\", Color) = (1, 1, 1, 1) }\n    SubShader\n    {\n        Tags { \"RenderType\"=\"Opaque\" }\n        Pass\n        {\n            CGPROGRAM\n            #pragma vertex vert\n            #pragma fragment frag\n            #pragma multi_compile_instancing\n            #include \"UnityCG.cginc\"\n            struct appdata { float4 vertex : POSITION; UNITY_VERTEX_INPUT_INSTANCE_ID };\n            struct v2f { float4 pos : SV_POSITION; UNITY_VERTEX_OUTPUT_STEREO };\n            fixed4 _Color;\n            v2f vert(appdata v) { v2f o; UNITY_SETUP_INSTANCE_ID(v); UNITY_INITIALIZE_VERTEX_OUTPUT_STEREO(o); o.pos = UnityObjectToClipPos(v.vertex); return o; }\n            fixed4 frag(v2f i) : SV_Target { UNITY_SETUP_STEREO_EYE_INDEX_POST_VERTEX(i); return _Color; }\n            ENDCG\n        }\n    }\n}\n";

const UDON_STARTER_CS: &str = "using UdonSharp;\nusing UnityEngine;\n\nnamespace App.Runtime\n{\n    [UdonBehaviourSyncMode(BehaviourSyncMode.None)]\n    public class WorldController : UdonSharpBehaviour\n    {\n        [SerializeField] private bool isReady;\n\n        public void Start()\n        {\n            isReady = true;\n        }\n    }\n}\n";

fn deterministic_unity_guid(project_name: &str, rel_path: &str) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(project_name.as_bytes());
    hasher.update(b"::");
    hasher.update(rel_path.as_bytes());
    let hex = hasher.finalize().to_hex();
    String::from(&hex.as_str()[..32])
}

fn file_meta(project_name: &str, rel_path: &str) -> (String, String) {
    let guid = deterministic_unity_guid(project_name, rel_path);
    (
        format!("{rel_path}.meta"),
        format!("fileFormatVersion: 2\nguid: {guid}\n"),
    )
}

fn folder_meta(project_name: &str, rel_path: &str) -> (String, String) {
    let guid = deterministic_unity_guid(project_name, rel_path);
    (
        format!("{rel_path}.meta"),
        format!("fileFormatVersion: 2\nguid: {guid}\nfolderAsset: yes\n"),
    )
}

fn resolve_linked_deps(root: &Path, linked_packages: &[String]) -> BTreeMap<String, String> {
    let mut deps = BTreeMap::new();
    for raw_link in linked_packages {
        let target = root.join(raw_link);
        let pkg_name = fs::read_to_string(target.join("package.json"))
            .ok()
            .and_then(|s| parse_unity_manifest_json(&s, true))
            .and_then(|m| m.package_name)
            .unwrap_or_else(|| {
                let slug = raw_link
                    .trim_end_matches('/')
                    .rsplit('/')
                    .next()
                    .unwrap_or("local-pkg");
                format!("com.local.{slug}")
            });
        let manifest_rel = format!("file:../{raw_link}");
        deps.insert(pkg_name, manifest_rel);
    }
    deps
}

fn render_manifest_json(linked: &BTreeMap<String, String>) -> String {
    let mut entries = vec![String::from("    \"com.unity.ugui\": \"1.0.0\"")];
    for (name, spec) in linked {
        entries.push(format!("    \"{name}\": \"{spec}\""));
    }
    format!(
        "{{\n  \"dependencies\": {{\n{}\n  }}\n}}\n",
        entries.join(",\n")
    )
}

fn render_vpm_manifest_json() -> String {
    String::from(
        "{\n  \"dependencies\": {\n    \"com.vrchat.worlds\": {\n      \"version\": \"3.10.5\"\n    }\n  },\n  \"locked\": {\n    \"com.vrchat.worlds\": {\n      \"version\": \"3.10.5\",\n      \"dependencies\": {\n        \"com.vrchat.base\": \"3.10.5\"\n      }\n    },\n    \"com.vrchat.base\": {\n      \"version\": \"3.10.5\",\n      \"dependencies\": {}\n    }\n  }\n}\n",
    )
}

fn render_upm_package_json(project_kebab: &str, is_vrc: bool) -> String {
    let vpm = if is_vrc {
        ",\n  \"vpmDependencies\": {\n    \"com.vrchat.base\": \">=3.7.0\"\n  }"
    } else {
        ",\n  \"vpmDependencies\": {}"
    };
    format!(
        "{{\n  \"name\": \"com.studio.{project_kebab}\",\n  \"displayName\": \"{project_kebab}\",\n  \"version\": \"0.1.0\",\n  \"unity\": \"2022.3\"{vpm}\n}}\n"
    )
}

/// Parameters for Unity, `VRChat`, UPM/VPM, and 3D Asset starter generation.
pub struct UnityInitArgs<'a> {
    /// Workspace root directory.
    pub root: &'a Path,
    /// Kebab-case project slug.
    pub project_kebab: &'a str,
    /// Snake-case identifier.
    pub pkg_snake: &'a str,
    /// Local `--link` package paths to wire into `Packages/manifest.json`.
    pub linked_packages: &'a [String],
}

fn push_unity_project_files(
    args: &UnityInitArgs<'_>,
    is_vrc: bool,
    files: &mut Vec<(String, String)>,
) {
    let linked = resolve_linked_deps(args.root, args.linked_packages);
    files.push((
        String::from("Packages/manifest.json"),
        render_manifest_json(&linked),
    ));
    if is_vrc {
        files.push((
            String::from("Packages/vpm-manifest.json"),
            render_vpm_manifest_json(),
        ));
    }
    files.push((String::from("Sources/.gitkeep"), String::new()));
    let rt_dir = format!("Assets/{}/Runtime", args.pkg_snake);
    let asm_path = format!("{rt_dir}/{}.Runtime.asmdef", args.pkg_snake);
    let asm_json = format!(
        "{{\n  \"name\": \"{}.Runtime\",\n  \"rootNamespace\": \"App.Runtime\",\n  \"references\": []\n}}\n",
        args.pkg_snake
    );
    files.push(folder_meta(
        args.project_kebab,
        &format!("Assets/{}", args.pkg_snake),
    ));
    files.push(folder_meta(args.project_kebab, &rt_dir));
    files.push((asm_path.clone(), asm_json));
    files.push(file_meta(args.project_kebab, &asm_path));
    if is_vrc {
        let cs_path = format!("{rt_dir}/WorldController.cs");
        files.push((cs_path.clone(), String::from(UDON_STARTER_CS)));
        files.push(file_meta(args.project_kebab, &cs_path));
    }
}

/// Appends Unity, `VRChat`, UPM/VPM Package, and 3D Asset starter files `(rel_path, contents)`.
pub fn push_unity_and_3d_files(
    args: &UnityInitArgs<'_>,
    ctx: &ProjectContext,
    files: &mut Vec<(String, String)>,
) {
    let is_upm = ctx.frameworks.contains(&FrameworkId::UnityPackage);
    let is_vrc = ctx.frameworks.contains(&FrameworkId::VrChat);
    let is_unity_proj = (ctx.frameworks.contains(&FrameworkId::Unity) || is_vrc) && !is_upm;
    let is_3d = ctx.archetype == WorkspaceArchetype::Asset3d;
    if !(is_3d || is_upm || is_unity_proj) {
        return;
    }
    files.push((
        String::from(".gitattributes"),
        String::from(GITATTRIBUTES_3D),
    ));
    if is_upm {
        files.push((
            String::from("package.json"),
            render_upm_package_json(args.project_kebab, is_vrc),
        ));
        files.push(file_meta(args.project_kebab, "package.json"));
        files.push((String::from("Sources~/.gitkeep"), String::new()));
        if ctx.languages.contains(&LanguageId::ShaderLab) {
            files.push(folder_meta(args.project_kebab, "Shaders"));
            files.push((
                String::from("Shaders/StereoUnlit.shader"),
                String::from(STEREO_UNLIT_SHADER),
            ));
            files.push(file_meta(args.project_kebab, "Shaders/StereoUnlit.shader"));
        }
        return;
    }
    if is_unity_proj {
        push_unity_project_files(args, is_vrc, files);
        return;
    }
    files.push((String::from("Sources/.gitkeep"), String::new()));
    if ctx.languages.contains(&LanguageId::ShaderLab) {
        files.push((
            String::from("Shaders/StereoUnlit.shader"),
            String::from(STEREO_UNLIT_SHADER),
        ));
    }
}
