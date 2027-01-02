//! Release guard for v0.7.2 (eeb86ae). Run after building larp with the release DXC.
//! Set FIREBALL_SHADER_REPLACE_DIR to check a staged package instead of the build tree.
//! Before building, use `-- --skip shipped_replacements` to check just the source invariants.
//! A new executable still changes the manifest identity. These checks guard the
//! formats and key inputs, not actual driver acceptance or a warm launch.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

include!("../src/retired_shaders.rs");

const SHADER: &str = include_str!("../src/shader_cache.rs");
const MANIFEST: &str = include_str!("../src/pipeline/manifest.rs");
const BLOBS: &str = include_str!("../src/pipeline/blobs.rs");
const CREATED: &str = include_str!("../src/pipeline/created.rs");
const SAMPLERS: &str = include_str!("../src/pipeline/samplers.rs");
const MAKE: &str = include_str!("../src/pipeline/make.rs");
const HOST: &str = include_str!("../src/pipeline/host.rs");

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
}

#[test]
fn disk_formats() {
    for (source, declaration) in [
        (SHADER, r#"const MAGIC: &[u8; 4] = b"VSH5";"#),
        (SHADER, "CacheKey::for_version(id, 2, &input)"),
        (
            MANIFEST,
            r#"const FILE_PREFIX: &str = "warm-manifest-v2-";"#,
        ),
        (MANIFEST, r#"const MAGIC: &[u8; 8] = b"VICMAN02";"#),
        (MANIFEST, r#"const VERSION: &[u8] = b"warm-manifest-v2";"#),
        (MANIFEST, "const IDENTITY: usize = 32;"),
        (MANIFEST, "const HEADER: usize = MAGIC.len() + IDENTITY;"),
        (MANIFEST, "const RECORD: usize = 32;"),
        (BLOBS, r#"const TAG: &[u8; 8] = b"VICBLOB1";"#),
        (BLOBS, "const HEADER: usize = 8 + 8 + 16;"),
        (CREATED, r#"const TAG: &[u8; 8] = b"VICPSOS1";"#),
        (CREATED, r#"const SHADERS_TAG: &[u8; 8] = b"VICPSHD1";"#),
        (
            CREATED,
            r#"const STAGES: [&str; 8] = ["vertex", "pixel", "domain", "hull", "geometry", "compute", "amplification", "mesh"];"#,
        ),
        (SAMPLERS, "const GENERATION: u32 = 1;"),
        (
            HOST,
            "Version: windows::Win32::Graphics::Direct3D12::D3D_ROOT_SIGNATURE_VERSION_1_1,",
        ),
    ] {
        assert!(
            source.lines().any(|line| line.trim() == declaration),
            "changed v0.7.2 declaration: {declaration}"
        );
    }
    let key = larp_pipeline::CacheKey::for_version("shader.dxil", 2, b"v072");
    assert_eq!(
        key.to_hex(),
        "0c0ea0fe3bb6cd93cb1ae92edfbc83b044a9e31106b0912894c3b327ae465a83"
    );
}

// Conservative source snapshots. Normalize checkout line endings and frame
// inputs separately so moving bytes from one input to the next is visible.
fn pin(label: &str, inputs: impl IntoIterator<Item = impl AsRef<str>>, expected: &str) {
    let mut hash = blake3::Hasher::new();
    for input in inputs {
        let text = input.as_ref().replace("\r\n", "\n");
        hash.update(&(text.len() as u64).to_le_bytes());
        hash.update(text.as_bytes());
    }
    let actual = hash.finalize().to_hex();
    assert_eq!(actual.as_str(), expected, "{label} changed since v0.7.2");
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            paths.extend(files(&entry.path()));
        } else {
            paths.push(entry.path());
        }
    }
    paths.sort();
    paths
}

#[test]
fn translation_inputs() {
    // build() hashes both the translator and shader_cache.rs itself. 0.9.10 moved
    // this one on purpose (raw reflections, light probes, cables): every shader is
    // translated again once. So did 2.0.0 (skin tiles, untraced rays, packed pairs).
    pin(
        "translator",
        larp_shader::sources().iter().copied().chain([SHADER]),
        "d751de59ebedf6d68a8a9de9add71f00c7377bf227346a6465448b3cb0eb1232",
    );
    // Per-program rules are deliberately excluded from sources().
    let src = repo().join("crates/larp-shader/src/emit");
    let rules = files(&src.join("by_hash"))
        .into_iter()
        .filter(|path| {
            path.extension().is_some_and(|e| e == "rs")
                && !path.ends_with("reflection_tests.rs")
                && !path.ends_with("sun_tile_tests.rs")
        })
        .chain([src.join("sites/table.rs")])
        .map(|path| fs::read_to_string(path).unwrap());
    pin(
        "per-program rules",
        rules,
        "d0cb8d13b840650c3e7470da1932b4a7b2ed71ef23d1b7db73372c788c819c19",
    );
}

// The private key builders have no single version number. Limit the snapshots
// to the relevant sections so e.g. changing the worker queue stays possible.
fn section<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
    let from = source
        .find(start)
        .unwrap_or_else(|| panic!("missing {start}"));
    source[from..]
        .split_once(end)
        .unwrap_or_else(|| panic!("missing {end} after {start}"))
        .0
        .trim_end_matches('\r')
}

#[test]
fn pipeline_keys() {
    // 16x anisotropic filtering (`LARP_ANISO_16`, on by default) moved three of
    // these: the identity names it, `build` raises the static samplers it is
    // for, and `samplers.rs` lists their 16x forms after the title's 27. The
    // names of the pipelines without one stay (`places_lookup_encodes_title_and_unlisted_with_generation`),
    // and so do all of them with the option off. 0.9.10 moved the first again:
    // `apply` stands in the same section and got the checks for the added shaders.
    // `identity` itself is as it was. So did 2.0.0, for the shorter shaders' switch.
    pin(
        "warm identity",
        [
            section(MANIFEST, "impl Parts {", "fn exe_hash()"),
            section(
                include_str!("../src/shader_replace.rs"),
                "pub(crate) fn identity()",
                "fn folder()",
            ),
        ],
        "f1cb6fa2a7b9da64190382fc1d7bdf010f2e6ee6da5eb448d56657a333c89c7d",
    );
    // Only the constant for `stalled-pipelines.txt`, a new file beside the ones
    // in this section, moved this one: 4000 pipelines get the same keys and blob
    // names from this code as from v0.9.2's.
    pin(
        "pipeline keys",
        [
            section(MAKE, "pub(crate) fn key_of", "\n}"),
            section(MAKE, "fn quad_key(", "\n}"),
            section(BLOBS, "pub(crate) fn name(", "\n}"),
            section(BLOBS, "fn path_of(", "\n}"),
            section(CREATED, "const FILE:", "const STAGES:").trim(),
            section(HOST, "pub(crate) fn describe(", "#[cfg(test)]"),
        ],
        "36de3299191f2cee35fb87f791ee4acf3cd14f9f47911b237241a8bbdbc90fe2",
    );
    // Stage selection, shared SRVs and descriptor flags affect the serialized
    // root even before the first root parameter is pushed. Start at fn build(
    // because HostPipeline::new intentionally routes only the two NVIDIA
    // sun-tile compute shaders to lean=true without altering fn build or any
    // other pipeline's root signature or blob key. 2.0.0 moved this one for the packed
    // pairs, which swap the code of two stages and leave the bindings; they are off.
    pin(
        "root signature and blob inputs",
        [
            section(HOST, "const RECTANGLES:", "pub(crate) struct Stage"),
            section(HOST, "pub(crate) fn table_srv_range_flags(", "\n}"),
            section(HOST, "fn build(", "let make = |desc:"),
            section(HOST, "fn code_bytes", "\n#[cfg(test)]"),
        ],
        "e5347476e0d7a3fdc45aa98cf924311b652a9a7f3e1eacd2a4f15b70b2a68d1c",
    );
    // Include the conversion both to and from sampler words, as well as
    // the ordered table and the places appended to the serialized root.
    pin(
        "static sampler encoding",
        [section(SAMPLERS, "type Words =", "\n#[cfg(test)]")],
        "ba47dfc9242eca6e56d878c34fd9e8fc3497eee9fe3efcc4c751cab4400d5a38",
    );
    // Identical keys still miss if the host bucket or payload format moves.
    pin(
        "pipeline blob directory and payload",
        [
            section(
                BLOBS,
                "pub fn use_pipeline_cache(",
                "pub(crate) fn save_created(",
            ),
            section(BLOBS, "const TAG:", "fn hex_pair("),
        ],
        "5fd62137430a8b0d9804e5d61106493350da9db0e39b9e329d18a59fd6d8c074",
    );
}

#[test]
fn replacement_inputs() {
    // A stale build tree must not hide a source edit, addition or removal.
    let dir = repo().join("shaders/replace");
    let sources = files(&dir)
        .into_iter()
        .filter(|path| path.extension().is_some_and(|e| e != "md"))
        .flat_map(|path| {
            [
                path.strip_prefix(&dir)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .replace('\\', "/"),
                fs::read_to_string(path).unwrap(),
            ]
        });
    let build = include_str!("../../../apps/larp/build.rs");
    pin(
        "replacement sources and compiler options",
        sources.chain([
            section(build, "const STAGES:", "fn modified(").to_owned(),
            section(build, "fn compile(", "fn stage_replacements(").to_owned(),
            section(build, "fn replacements()", "compile_pending(jobs,").to_owned(),
        ]),
        "4d07d7efa568a9090978f394fe13a4996db2972baaa94e9aae6873529f65b69c",
    );
}

// larp-gpu has no SHA-256 dependency. Use one batch of the platform's
// checksum tool, with file names passed as data, never as shell code.
fn sha256(dir: &Path, names: &[String]) -> Vec<String> {
    #[cfg(windows)]
    let output = Command::new("powershell.exe")
        .current_dir(dir)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r#"$ErrorActionPreference = 'Stop'
            foreach ($name in $env:VODKA_HASH_FILES.Split('|')) {
                (Get-FileHash -LiteralPath $name -Algorithm SHA256).Hash.ToLowerInvariant()
            }"#,
        ])
        .env("VODKA_HASH_FILES", names.join("|"))
        .output()
        .unwrap();
    #[cfg(not(windows))]
    let output = Command::new("sha256sum")
        .current_dir(dir)
        .arg("--")
        .args(names)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let hashes: Vec<_> = std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|line| line.split_whitespace().next().unwrap().to_owned())
        .collect();
    assert_eq!(hashes.len(), names.len());
    hashes
}

#[test]
fn shipped_replacements() {
    let package = std::env::var_os("FIREBALL_SHADER_REPLACE_DIR");
    let dir = package
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| repo().join("target/shader-replace"));
    assert!(
        dir.is_dir(),
        "missing {}: build larp first or set FIREBALL_SHADER_REPLACE_DIR to a staged shader-replace folder",
        dir.display()
    );
    let expected: BTreeMap<_, _> = SHA256SUMS
        .lines()
        .map(|line| {
            let (digest, name) = line.split_once("  ").unwrap();
            (name, digest)
        })
        .collect();
    assert_eq!(expected.len(), 466);
    let mut names = Vec::new();
    for path in files(&dir) {
        let name = path
            .strip_prefix(&dir)
            .unwrap()
            .to_str()
            .unwrap()
            .replace('\\', "/");
        let Some((stem, ext)) = name.rsplit_once('.') else {
            continue;
        };
        if !matches!(
            ext.to_ascii_lowercase().as_str(),
            "dxil" | "views" | "interface" | "cbvs" | "srvs" | "tsrvs" | "tuavs"
        ) {
            continue;
        }
        // apps/larp builds retired shaders too. Only the packager excludes them.
        if package.is_none() && RETIRED.contains(&stem) {
            continue;
        }
        assert!(
            expected.contains_key(name.as_str()),
            "unexpected replacement: {name}"
        );
        names.push(name);
    }
    names.sort();
    for name in expected.keys() {
        assert!(
            names.binary_search_by(|s| s.as_str().cmp(name)).is_ok(),
            "missing replacement: {name}"
        );
    }
    for (name, digest) in names.iter().zip(sha256(&dir, &names)) {
        assert_eq!(
            digest,
            expected[name.as_str()],
            "SHA-256 differs from the release list: {name}"
        );
    }
}

// The replacement shaders of Fireball 0.9.2's published Fireball-win64.zip (SHA-256
// 3ec24ca5f8824e6763a60c37feed94fe34be5ff3247b14a75859376bae2a2948), so an update
// keeps players' prepared shaders. Two are newer, changed in 0.9.5 on purpose:
// 07c93bfb77fecebb.compute.dxil and 4e816e1ef600ddcf.compute.dxil. 0.9.10 added
// 55 shaders and their declarations. 2.0.0 added six with theirs and changed five:
// 1cd9bc634417a981, 48e74d16cbfa45e3, a9a0b814cd938ec0 (pixel), 34992f2b65a789a5 and
// f0c91b4d2578f5bf (compute); the rest are as they were. Built with
// Windows SDK 10.0.26100.0 DXC from a checkout with CRLF line endings: the text
// files' hashes follow those too.
const SHA256SUMS: &str = "\
de3daa9ed4448c0a306cff3dc79f18f15428899816ecbdde098fea1123be51bd  002e93a6cc2aa355.compute.dxil
1d48092f7ddacfac7162f30d7f12e4801a52840c5072d732af0931e748c80908  002e93a6cc2aa355.compute.interface
7126f85a9f064e7dccc50e3bb2ebbce23331ecee544da7cb6b2c5ff1f0e739bb  002e93a6cc2aa355.compute.views
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  0184869d6e47e5fa.compute.cbvs
58b78355aea678e48d9bf0338e62b567609dcf954b06bdacb47f2e7e4820678c  0184869d6e47e5fa.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  0184869d6e47e5fa.compute.srvs
0c1529f78e6af695d69a654e91f2cdf81d302f5fd89a6504c9f651912c335abf  0184869d6e47e5fa.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  0184869d6e47e5fa.compute.tuavs
3c8229cb935c48aac4aa437f4c009710399874f9bf46faab8859ea2409ae60e8  02737aba304c298a.compute.dxil
877c95c95cdf63b96a6f7a9369f70e439598fe886a46930c163bd4e344c05c1c  02737aba304c298a.compute.views
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  037ba4fa5aecbf89.compute.cbvs
6ad07d9492e3bb8731f800943e99be6e91477dd17c6d91d2cfa20849e8c76eb5  037ba4fa5aecbf89.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  037ba4fa5aecbf89.compute.srvs
ed26165d357b465077cd5c5ab6edc4b1f0bb982432f8d2f305f494dd9ae59f4b  037ba4fa5aecbf89.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  037ba4fa5aecbf89.compute.tuavs
a01054f0364d8720cf10f2215226a799bd22f1d4552e0f5d6da0df1b11147eeb  07c93bfb77fecebb.compute.dxil
f075e8bae00fd0f80d636bb15bf5c68c0ea430870de2efdfc5ce2fcf6fff67c3  07c93bfb77fecebb.compute.interface
73129455323847d38a3d3d6e7b79b5e841417beaf42933924bacb4298f336391  07c93bfb77fecebb.compute.views
f18974b2d75cbb4a7914078a9403428b71c0850f100ac00615c3a9035e9e2e7d  07fb4c723c4241ed.compute.dxil
fc22d5847a358bc57bb6d5b33ffe8f093d4487eff3c8bdcf0017e62ddc16e594  0873f80dd84a3c5c.compute.dxil
3d6eeba8a1ab25a37a93877f12d2abe8bf2e5465a24ad2bb7d787597a8197656  0873f80dd84a3c5c.compute.views
b3ccb33bf8dee58a08ce6980ff7f1a7d05f230484ba3afa977f4db0e0b1d7484  08e50a381bf0a55d.compute.dxil
bffc79f1ff487e6dc688aed8c5eec8148b18389bd6a3385b14e075730956fb8a  08e50a381bf0a55d.compute.views
e18d7675be3fe02bafd37e77da180ede343d36c1f28a7ff10d3b4bbd6062cca3  0908c3a85098c08c.compute.dxil
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  0a4eca09cad151c0.compute.cbvs
034f5919c73bc80bb1a661da0aa3b8f74d17f103ddb1bb4830a25cce4c09e863  0a4eca09cad151c0.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  0a4eca09cad151c0.compute.srvs
ed26165d357b465077cd5c5ab6edc4b1f0bb982432f8d2f305f494dd9ae59f4b  0a4eca09cad151c0.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  0a4eca09cad151c0.compute.tuavs
ee22288faafb63950e59a6386ece66719fa1995cbd631f997db21ac5404f8b44  0aa7934094794dbf.compute.dxil
63cf667104a90d0ac6fdd27801d77fab2b4cefb508df65b0ff4704e0fe6fda1f  0e64f14fae060d04.compute.dxil
6c1730e02e084751a8e948605ee01fc74906234b8651b189ded108857b2e9f09  0e64f14fae060d04.compute.interface
5312edea3305fcc21165bee3dec7f9f8ace21897573f022766e16e78ec945c15  0e64f14fae060d04.compute.views
7357a5d9a47e6cac913560451a0b63c9aaaa88b9caeab0f420ad92e5253cd625  0f9382de73901605.compute.dxil
fc87b032423b103b21b45605e9016f95818075f9f88d8a8988c86debd7abd273  0f9382de73901605.compute.views
2dca5f84380c8bac8de3f601498e2893535ecdc7658463f48461d069f0bdc488  0fa0a1fcb90a8d21.compute.dxil
b53ca1d46d93935af99bc2546eb26e808c3d7d531e00f7fda4f7da682762cdfb  0fa0a1fcb90a8d21.compute.views
1c258840006cf4a087331ea8fa0ea24cfa5908b6aafe7926537c74956c4c6e52  117143a278e9a631.compute.cbvs
7da5e632d97820326693d52dbc1385b494c7770d877b459be0b6f639b967b957  117143a278e9a631.compute.dxil
55f32cdccd5a8443841013163442a0c8a3861d9e3fbb4a2e0931fb3ea9c904bd  117143a278e9a631.compute.srvs
e705501c1566ff974d770c0f24878416b025a43ebfa378ca93a0a18918e4811e  117143a278e9a631.compute.tsrvs
7952535f15b28604178c90116d1e26572ce1fa8eb2e779387d7138a187a4ea2d  117143a278e9a631.compute.tuavs
75198d4dd4302267e159107079ec4aecfcdc374f36dbf209ee5f89ef5d5416f4  11bbed94ee7a3243.compute.cbvs
d45189009df6fd8408d51daf5e9776d93ef3e44a478d519397ee0b05a83a3ffd  11bbed94ee7a3243.compute.dxil
13715fdee4bed0e029628bf1b6772456afff61101a6c72930e7074fdacfc0781  11bbed94ee7a3243.compute.tsrvs
c8b62a1eb34995a03d110cd3c3a23d278e9ae392687ca9e7e2ed36047b071525  1250dc0656b3c091.compute.dxil
2f3cfc3457fca89e447a4d5699b0f5c7e7948cc7f3088dea93697047c05056fd  1250dc0656b3c091.compute.views
a18afaaec5b07e741e5f7ff2a1e2c689f2a79f6e52138afaf46c9113b0d82a83  136986812880cead.compute.dxil
bb956a87eab22dc5f24a77105b5e906f4b8e10d23b8b1f39c9981f95424f8d64  1702071f810bed34.pixel.cbvs
a667fc270e11fe196d7365b07b5067a051142a2bbdf4001efc279fb5e28ddcf1  1702071f810bed34.pixel.dxil
e87485f821060fe319d630f116f774d667c810a2f832ad65a82a8a637cc4e089  1702071f810bed34.pixel.srvs
32cf083f40cdc1f74387d010b00b4fe64f9b0a9982fd577c969396ac12dd8a65  1702071f810bed34.pixel.tsrvs
0e64167f4421b4d21ebae25806494f873bf8be56dd164df7ee9ca9d982cf5626  17829ac71aab4e8d.compute.dxil
7bb487730bb950575d38746ffb8f4e572831a30d0ed40f514c53f6cac51c47b3  17829ac71aab4e8d.compute.views
4fda3d7a6f808d71c5fba0b600c0008e4ef76138248e7918ecd1ea34c8fb9d1a  191ecaed66eea3b1.compute.dxil
6d2ca7a34c622e4f7ecdf4f7eeb1d00e238d559da9c016540efb9cba189236ea  19acd330dacc8f32.pixel.cbvs
4ca74b036cf8734f3f19fab57d22399ea02794e9db3a71764a979a5b78597e78  19acd330dacc8f32.pixel.dxil
f9f5798b43a71bf4e27bf22f59efffcc2b52705c05885ce00c87dc31bcc12692  19acd330dacc8f32.pixel.tsrvs
b168302fea8bf1c70e9805c1863323992486e8356960153581df225090286c80  1aa247ed3653b616.compute.dxil
c489910351d5d2fc0f47b1d2ee061e40613d720357a2a7ec774f0b14fc262bfa  1cd9bc634417a981.pixel.cbvs
6d5418062f5931e46f271bcc6ad77aa97e80a7c0135e707c928ac3883c62ae2a  1cd9bc634417a981.pixel.dxil
ebdfb463baa51fea7818a5f7f6fef12a06441f43bee72191cc955bda80bb1799  1cd9bc634417a981.pixel.srvs
7e291d1986c1976fe24600015cb465df21dbe871b2abcbe02e5e2757c6f9edd5  1cd9bc634417a981.pixel.tsrvs
77d4d84216f4e3df078fcd687e597dcff446351456d765f1f5b5e4679ea346c1  1f1fbd86759b3da2.compute.dxil
2a22fb4aa058ab2a4bc65d925ba878e2d9af429163cae9f35313a8f83dacc719  221925bf9ed4e06e.compute.dxil
2a0ecaa86cd4df8c4137b1324b4a79e250f4e1b2e5676fff6e16de41ccbbac05  221925bf9ed4e06e.compute.views
dfe47a046771e2ef0d32aa97f95b4f0436aff1466c0e82d0cba770dfaa011088  22f3f0f74693bff9.compute.dxil
e45bc155913b06ad959604772748922894ed611a430f1bec46feeef4ca81eccf  22f3f0f74693bff9.compute.views
2b2144a46ffd536f288755d332279e9993db13b7069d1c43dccbfabd9aa756bf  2561af9577c47289.compute.dxil
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  26cf79a814c4a7c8.compute.cbvs
4c9bbc48ea1da4fb40edf2fce66871b61c13c03034dfaad491ead5f5483fbfb4  26cf79a814c4a7c8.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  26cf79a814c4a7c8.compute.srvs
d6316efc3238adcd5e87e30ba7586ad48f93f0d8322547b3d0752ce21aa5378f  26cf79a814c4a7c8.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  26cf79a814c4a7c8.compute.tuavs
bee37053c75f0431dc5a3ca9ddaca65c8258cf388e2eafbf9cc5f5713793740c  2809db6c31de483d.compute.dxil
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  2862e80ae0bfbd1f.compute.cbvs
e46947a56a5ba851a5bf1c385a2dc81945f7fb192eabc1e7623398cbc78ba34c  2862e80ae0bfbd1f.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  2862e80ae0bfbd1f.compute.srvs
0c36c102c50ff9c1e5ab7430ff6c695ee0589454889cfd642f6ba03d1da4810b  2862e80ae0bfbd1f.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  2862e80ae0bfbd1f.compute.tuavs
7f315a93f22c49efbcd6eaefef547bb7a79af425ae117eb595276c6f56769fdc  2af15279e972b948.pixel.cbvs
501c62d4dd3da9060f062cfa491470ccd725652c7cdce7c91b9619c6ce0eaf9f  2af15279e972b948.pixel.dxil
74cf34ece3e0dbdadb9d4765ee472f315347c33ce45852cfd5d97ec965ff7b8c  2af15279e972b948.pixel.srvs
c1fd784c0a5193b219128e4cb2977faeef401b1cd84ae0502ad6ee9ca22005e7  2af15279e972b948.pixel.tsrvs
2c794ea095ed82895dc69abff304967c8a4a1ddc25bbbd83888d65011a1ea76a  2da4beb386509b77.compute.cbvs
70271fbf3cf84f7a8ec0d25f5399409b2c66ac94f8b1fb5e31ed35f746600d07  2da4beb386509b77.compute.dxil
dc739216003aee3a06dd91cbaaf954ad5378b99afb9655a57026a5d84133cc77  2da4beb386509b77.compute.srvs
609801a0f8a9e2ac4f175eb1274a49314d0f55548131887b67e33ceba5a1fd3b  2da4beb386509b77.compute.tsrvs
19943e801080dbb236cc4c43c3a799544742ab3a5001d4116edadfbb34c33347  2da4beb386509b77.compute.tuavs
282fa27320b215a4f5b8294153806698c27e9cd1b0fa0045860c7d66b6979456  2dc364df5d3278b8.compute.cbvs
1dead51cd3fc111835d5cf7c31b7a7948781802631873f1af435b88f3099fa60  2dc364df5d3278b8.compute.dxil
49d33864a5f0212313268e5a7076e6f658da884ccde93cf7d4698b3acfbbf9de  2dc364df5d3278b8.compute.srvs
352cb22744cb5aed96288cca5f19ca7aeb452bf7a818a88a30f05efd66289281  2dc364df5d3278b8.compute.tsrvs
aa3bf41c5350eb4b7e634c7966d0e80aae2fe4579a1814f0b7a6bd722f3919be  2dc364df5d3278b8.compute.tuavs
4b6d3be566da2a7c9e1c0d745e5f6218d110d90fea840f9abaf41ccfe5b168eb  306e8053bb5c7b83.compute.dxil
f3ad218639a6aad1a8110a4f27006ce13f083bad981818e0b0377a8d49ab2b23  306e8053bb5c7b83.compute.views
9a134469c1f4a7fb99836716156a1e447a0d028570c46be6d90446c638a9112e  32ed072b9f845048.compute.dxil
d913c2d182243a86697638bccffd4e40758be4360444768a9152bdd06361fd06  32ed072b9f845048.compute.views
9af531f6273c89c7192e35a01dc0095fba7e340291af5a53f7332f57b3f72b33  34992f2b65a789a5.compute.cbvs
6f85e97429b9edb131d06a7223f828d68675a0eb23f9e784690d1c102d20e919  34992f2b65a789a5.compute.dxil
fd61d24da0a98a35b3741fee7aa5b7a4669e99e46147444f37eeca15ad60755c  34992f2b65a789a5.compute.srvs
7287cb66f5fb25f0b2b2fa9c271f30874868d2f48eaa7e977ce5cbf61bbd3237  34992f2b65a789a5.compute.tsrvs
e6c00f07ce946aaa1475d63fd29c0f2f984768deeca52a55bcc8c260f5243d8b  34992f2b65a789a5.compute.tuavs
65dd39cfd716cd51553edbd636b15efe9f2475244fedfa4d516495a552461114  34fb51b8a0312e82.compute.cbvs
00abc2bb5426b86056f16736fb7ce2ac74ccbe4d5bf96186959e2dd3f50785f4  34fb51b8a0312e82.compute.dxil
cc9c2c8fe03354a93e6d2c9442d67e9eda41d5a4bad127119ec36cf642064687  34fb51b8a0312e82.compute.srvs
1c3a2c9faab01c94adf4a9495d6518dee9b26623a3b998d4aeea1ee73443bd50  34fb51b8a0312e82.compute.tsrvs
d9a3b2e6824862728c862be06626eacfe1fda6fae29d0c1c665e1f35f43b89c3  34fb51b8a0312e82.compute.tuavs
a25179267ac1c7d375cfd5684b82f34d33d56849a0b0eb2007517b4c7152f88b  3592426e3e9142d8.compute.dxil
ef51106a7e4d434224cbc6ca94d441c1a76a22c0bbd2acdf470e68788b80bc46  3592426e3e9142d8.compute.views
2ac18138054be2e7c845aaa67cd01726216d62e7049956c2aef4a75157ac4337  36f04a4ed0ad1d9b.compute.dxil
7d23429092f44a34548ea7896c60b10db63a38acf41884b1f19c1b79c105e2cf  36f04a4ed0ad1d9b.compute.views
9cd8c4f5acb5f943bee9ef57f21b8e96c2a7cc2fa0924d13201fa6fad1c1049c  381ef16494cc782d.compute.dxil
e0587003be55432308f06ff4043d1c93174446c5938a08c7932a9a1da9b3e260  381ef16494cc782d.compute.views
2d4e7f651465accf77a5ca310ab7b0e74cee88aaf5dbbfe2bf0759b9e8f2fced  3adb6fc86da11a5b.compute.dxil
38ea977e8549d83e71b7aabacd7689a621fb180e33ca112d311fd536112090b3  3adb6fc86da11a5b.compute.views
5fd9097c4827804d319afc81d7bc8f67aee1c55e70b772e72298d35253c59095  3d121c93c7f9a057.compute.dxil
39b1371c4493b018e14ecbbd2ff75e078da5656bcf1cf88e771899b534ea5d15  3d121c93c7f9a057.compute.views
4aebe497dd67a11a3b28509c044a0e7d97aa61d3c994a065f9d6644d76362d47  41d9434155880e8a.compute.dxil
c759c0fa0ba6fc056f8573176b3271844c9d38b0799d40627e921e394a871bda  41d9434155880e8a.compute.views
3ea54ba5b15b6269b824bb10e53a69ff17875d3a841d0f448b61c6b6eb412b9c  43ce3255529b200a.compute.dxil
e16d4b6d9b6f933e4adc3e728f59c208b6e1a345410972dd846021292d2ca3c5  43ce3255529b200a.compute.views
dc8a61ce561ac1f01c03a85095ae631c1f84c4860f216e32fd79fb8932801144  47c46db387f30d7e.compute.dxil
8a89cb407d20fccec866b7b1df8ff997a4498619b8cf363cdcfa4e2e435b7c09  47c46db387f30d7e.compute.views
3209bd192d4c6c49fa89584011f96861a95cfcde55e71d8089cfd4f10e0f4d4f  481d8caa494c661c.compute.cbvs
1b1a960ef253552a4c916480bcf832a68dfc32c9e960f01de3e552a1498acdab  481d8caa494c661c.compute.dxil
4f8024733b5f5ec05c144368aaac64ff68d14e74d3f90ee4fb85f5e8637e7ced  481d8caa494c661c.compute.srvs
3d989be0fcf304154359d0618b133c35f0bc011c70716387ed357f51d46fba71  481d8caa494c661c.compute.tsrvs
29db8735e8efeea26f4a7cef324899070ce897020ea969f261b477f86432f41a  481d8caa494c661c.compute.tuavs
c3ea9cc1dadd1c7f59e5a63a785d63ccb7222cd3e9ee01b805aee48f90a425f4  488b12f581b37bfc.compute.cbvs
81be71c903259073c15af75c974a159c9c445231b52905c03ce3c1076f6accb5  488b12f581b37bfc.compute.dxil
8d11d044dd8b881175578a7bef276aa0497148dd7f5929b15f436ca35d17a651  488b12f581b37bfc.compute.srvs
90b813195f8ea6f5b14237b1c835482b817415ba9669d4ec3261969b37e7de37  488b12f581b37bfc.compute.tsrvs
4a0e8f093f08a03ed2757ee12de8dae193f54f6202b987c0e17bab1fe7d52e8c  488b12f581b37bfc.compute.tuavs
fb91406f8d48451d03ca2301d6febdef2e8f797c4077d9d3398e5ccff7edabc3  48e74d16cbfa45e3.pixel.cbvs
662e2e18a9d3350378af4ba2a7bded9be45c08e4b020e738e695622834635856  48e74d16cbfa45e3.pixel.dxil
960415a673b04a7f7cbf3f794da71a99431c217bbb81b252e028666b2cbf47e7  48e74d16cbfa45e3.pixel.srvs
600fdfbf816034d56f36a4f5fdb05fbdc466c92560dd2778dfdd811326cca54e  48e74d16cbfa45e3.pixel.tsrvs
6ffb1072ef76f8a82ce0acbaad876281abd320f044739ba12de4473a7f0f6825  4e816e1ef600ddcf.compute.dxil
6395f1a1c9fdeb8ee5bb9c76e8d90a10f74b9d63c0360a5978ed3a53b11d8c28  4e816e1ef600ddcf.compute.views
dd51702e3d325fa83c6bb70f02234b0ea7253d12e3fe7d9ea28316df8f788886  51ada146938b49a2.compute.dxil
3d6eeba8a1ab25a37a93877f12d2abe8bf2e5465a24ad2bb7d787597a8197656  51ada146938b49a2.compute.views
d844d50d132dbb66030bf777045ab9c025401b03cb54fcde1be7ab41c34042b3  534b3645dd344ab2.compute.dxil
d3d8acbaff7af277f5d0b1bae6ae85a88b1fa298cee556bc839ee96e7387ccc3  534b3645dd344ab2.compute.views
8212fde51f65f11d4f92d88e9d8f7c294a0c70e34a7cf689cde7b69e9d4272ae  559d9f0184e15fe3.compute.dxil
db10a48d6a086b51257543c7d3d2da86e28c138125ab7ceb1859ca92b31fb7b6  559d9f0184e15fe3.compute.views
10bca36a198d85078eab6268567a14d7ada8b0d5334b549f88bf25c7b436c55f  5630e9f88a7bf24d.pixel.cbvs
3e0c1700d3cf9cb54fe396d684d47016ea4e24061fae034ad91886d151b6ba73  5630e9f88a7bf24d.pixel.dxil
e23903a2337dc23455c5fdb7742897ebf49e968abc348a1592e2fa836afe4f14  5630e9f88a7bf24d.pixel.tsrvs
f501789ef2c0b5b4597267511f57715fc266817363e92d0da925217ebf4addc6  577248728544d74b.compute.cbvs
8e9e43cd0f699edce3bdbe02775fde07cb832662cf0de9b01e0af7467917e6d6  577248728544d74b.compute.dxil
877cd63e9f6a095300bd482a002fd6bfb0990ed3f8f8cd96c19cfac7473ff2dc  577248728544d74b.compute.srvs
5f3d8668df0925d1204dd264638d8f21edd9587038be7675d3a49b7d38822d02  577248728544d74b.compute.tsrvs
37f6cd36b2f2e6abbfedd45e3835b5f325454af43957e5f97f205ca726600584  577248728544d74b.compute.tuavs
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  5d31643ffcd84085.compute.cbvs
8b35a5bcc8e415b4d752d9312e1e4e92a94fbc45e2faf78acf7a56f29858af2f  5d31643ffcd84085.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  5d31643ffcd84085.compute.srvs
ad0b591fa1eb8b0f75a72dff02d06ee794035672ff8a90c5fa69dd0bca48e345  5d31643ffcd84085.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  5d31643ffcd84085.compute.tuavs
55f98d3f9ce4b082f55cef96ac8dafc513dbd563eee77c1aaaf2f8e8b5865483  5e197ce95da2d6ad.compute.cbvs
e61b78e0910aa7cf49fef310b91ce69eab628c5f06bdcc4acb57ced6a3e6df14  5e197ce95da2d6ad.compute.dxil
34cc55eab282a611a95d8e7d13a419e7346290173e8d6ed7fb12b2234776bf7c  5e197ce95da2d6ad.compute.srvs
4a824f7aa61b75ac52e6e87e88c192a2a924d03dbbfed15e7c8d78e063d5449a  5e197ce95da2d6ad.compute.tsrvs
6e6e147ea387cdc950dceff3a96e3a5f933881f840857174c5fed4bb1041f157  5e197ce95da2d6ad.compute.tuavs
a8e5df7a39f600e241f1504795f05451db1d7adbdcc3e50387514cccb8f1134b  5f13c9550dc4ab39.compute.dxil
f1903fdc38e9a6facfbe02204bc8f6924651508acbf4b20beeb786a6a24b726e  5f13c9550dc4ab39.compute.views
202a900b650c139819845cb1f93c1462c1f811a19107ecf1c62b871da6aec8e4  6318f669e4f17d65.pixel.cbvs
15e51a84974b0e2bd039ad6d429f4683c07d89d83470000c1011be3c4b091e50  6318f669e4f17d65.pixel.dxil
06e3097a3d95f2136f6d508ecf847ef3b2daf77ee0de518d6b5ceaa06e30646f  6318f669e4f17d65.pixel.srvs
f472dc8898949a3481d4d40b7fc1abd742858fafbf08b93e42f355cce8c25523  6318f669e4f17d65.pixel.tsrvs
a138cc76dc1d4d4c33a14a3fda1dc5141a307986312650444141689cf2e52635  645f920002a6a43f.compute.dxil
1f85d50d059838331326db437973151d08f2c38c06f85f00938ef58c51c0970d  645f920002a6a43f.compute.views
1b43ffc5cb3cf7e757d02883debbf3bb9eab18879b358f983151dc32d0254c25  65de113e23fa4fdd.compute.cbvs
d521a6bb96ea9cdf33f41880e616951ea4b71ba0fe010e6829f9988396675de5  65de113e23fa4fdd.compute.dxil
afcf6a917ccbadcd26c812529998953f6eea2772ed81b03432b565b99cabe01e  65de113e23fa4fdd.compute.srvs
0d2ddba38c40f2fbb5f7c59fd1a32a97fa1ac15f14ecfa611de2798eaefde27f  65de113e23fa4fdd.compute.tsrvs
9d80cb1a5f95dc8822f9f44ea95b9ef905e71e4c6d8e40b809e482b8eeb2978e  65de113e23fa4fdd.compute.tuavs
4ea09ac3276ed428362a11e0b8a123d71b35fe67c1252d5663dd35e00d00cb0a  6871d6e4b3ac9a10.compute.dxil
14f776ab49318aed18cd36f4d4c8ab767907c90a9afa06569c1baa8b07b3182c  693d1d787d4a22eb.compute.dxil
682e4e34d150c0028d266860a2f601e2c487b8598e93676371ccc8ec6546fd96  693d1d787d4a22eb.compute.views
4ba11031f0145576ead534b30daf73d8cf3427e4df06f70b9bf598b7cd28f9e6  6d7fe7745ab9c6d8.compute.dxil
ac1d543e36c1e554482959087b2e367f8136394d2b7c2c1e0b35d5b323d24ad7  6d7fe7745ab9c6d8.compute.views
e5272dd3f50b797b16588a7bcce4ea8e4ff20028e520d0e7602bcbe7eaaedd26  6f225b641c5b0708.compute.dxil
a0fa697391852ba342f3ee8c90e07e1f7bd97bc98fb25011c0b78e3711afcdb0  731a39171b568298.compute.cbvs
da2c64537ef37e98175ca49db1c07dafe7f65eb8b7c3699268ea8244301ca1a4  731a39171b568298.compute.dxil
5e1f7348cab924bae4e461c930149864263492bf718ebf4de0f1d82a0d1984d0  731a39171b568298.compute.srvs
41912260381bc8fc89505003a22c51321c64df8854d29d7f30df7537fc679dc3  731a39171b568298.compute.tsrvs
dec77140f0050f4f22b210b43f6fb12b21deb67bcbf9858e6394a2471c26defe  731a39171b568298.compute.tuavs
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  756fa3f4e4b4e935.compute.cbvs
d801adcb53eebacec3f47e24bcf8ae5d440e75a1110f6fb797b6770c5c9fddf4  756fa3f4e4b4e935.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  756fa3f4e4b4e935.compute.srvs
0c36c102c50ff9c1e5ab7430ff6c695ee0589454889cfd642f6ba03d1da4810b  756fa3f4e4b4e935.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  756fa3f4e4b4e935.compute.tuavs
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  776d835da5ffa646.compute.cbvs
df3170811b7f735bff36ab606bdc0d9cdf32852e493e7dac3f2ae4dc73e39187  776d835da5ffa646.compute.dxil
82f52682e007de243153d9c5e4a7e20fba7e4f5a958d69bebbc8a6e3af71702c  776d835da5ffa646.compute.srvs
8c688e2eeb6a22835ca787230f0ee534413b49fdefc3f988aff12e655e9f6332  776d835da5ffa646.compute.tsrvs
2695960b296a8f453fa175bdf8cc707236deb58c62984ee2c705d9c2e51dbb36  776d835da5ffa646.compute.tuavs
e6c0d426e3de539a423d71b26f4214dded58c7a2473dc3ea453c6bad017c01dd  7c1419b5888b6d38.compute.dxil
3f8f6d98b5080bb337212e0bde2cf40dd069fbb05be940c1905b0864f3c0258c  7c649c422f6208e4.pixel.dxil
8631b920274408295e18c058727de7c43a7f5f50ba115c136bd157f2ea7ba7a2  7e39ed4b99383eeb.pixel.cbvs
73a5649d1f5b6abbe8468efeca3d1899ab6b178ab3b16270836a42e33da7b3c9  7e39ed4b99383eeb.pixel.dxil
7f899e200a950f3eccdeb25fe1677c21edaf11447078cb28b07d475adddd2e18  7e39ed4b99383eeb.pixel.srvs
0fd58f67e92e898d55ed3aa62da2af300bebbcd4620da8e8a69ab9973db16852  7e39ed4b99383eeb.pixel.tsrvs
d6871bca3c9ad4e1cb0b14dcfd511f26d135b71532ab6f8bcb0e0ce587528455  7ec122fc9eedf367.compute.dxil
57617723f910e011eba98652829bc17e23253fce4e69a800bcd22895841fc27b  7ec122fc9eedf367.compute.views
2208170669b3237e10af323fba6576cc3df0baf10a9e4e70c43233c317f2c5d1  804b342cb4b9d1e9.compute.cbvs
b5cf67db705772a81d91882f85443fb35183ab5691b76b4336ac8bd22606093f  804b342cb4b9d1e9.compute.dxil
80cc437a6faf671dfcfb167a7d6b8f5ee800dc4637620de81eaea5fbc84a54ec  804b342cb4b9d1e9.compute.srvs
5e5f082b421a73fff961c1de43a95b070034d6dd434ecf8a21d74b7c2c611cbb  804b342cb4b9d1e9.compute.tsrvs
c2f404c52c26f3e6c73fb31d907bf6f3becf3bcae6b356cbd18b71f30b631c64  804b342cb4b9d1e9.compute.tuavs
ca13b230d9c1cbb77cb2b1e48fcccb53a7cc0339acd7968c6094f67bdbdde70c  813783478ebb80e6.compute.dxil
d81c1849900a9777cb9f8caebf042117d74818e1e19153d63e834d98acc1ca68  813783478ebb80e6.compute.views
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  84eafa50504bc9ef.compute.cbvs
a3a36ffdf06f938dacba8a504be9fa7cff7f43098881058ba1488bfbc28cfc22  84eafa50504bc9ef.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  84eafa50504bc9ef.compute.srvs
0c1529f78e6af695d69a654e91f2cdf81d302f5fd89a6504c9f651912c335abf  84eafa50504bc9ef.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  84eafa50504bc9ef.compute.tuavs
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  85f8e9aba7fde2a6.compute.cbvs
4bea9b0e985238ac7570502426322275cd4f8ddb0c564e322db2e0c9dd58a3b2  85f8e9aba7fde2a6.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  85f8e9aba7fde2a6.compute.srvs
bcb8dae965b5143fdf760f4f8fe3a56da193ef0fb264342463f4403a2ca5fc84  85f8e9aba7fde2a6.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  85f8e9aba7fde2a6.compute.tuavs
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  87df99711607dd60.compute.cbvs
79acfe72e656169cf5698d8e3eebd7371563c76d8ddd14c30dc2c142aa706a29  87df99711607dd60.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  87df99711607dd60.compute.srvs
ad0b591fa1eb8b0f75a72dff02d06ee794035672ff8a90c5fa69dd0bca48e345  87df99711607dd60.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  87df99711607dd60.compute.tuavs
805ccd02b248f8e0604219189e1b13f579d4d5ca395c8a421d6f4b4963f5e70e  881646f629ed5b13.compute.dxil
5427b56c951ebe9845073ddd634de502a206257fed4aefb63c590e8769adab5b  881646f629ed5b13.compute.views
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  8a7b68076089f7a8.compute.cbvs
ff6c5a6ba6f449892b1175bf190e640fa4489a0a77c5b832cf62db1668497601  8a7b68076089f7a8.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  8a7b68076089f7a8.compute.srvs
d6316efc3238adcd5e87e30ba7586ad48f93f0d8322547b3d0752ce21aa5378f  8a7b68076089f7a8.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  8a7b68076089f7a8.compute.tuavs
cbb62e76e10a6db46d7a9f75f09acbf30289401c13bd45acae44dc611b37aee3  8bbcbda6008eaa37.compute.cbvs
6c629f7120aaf72026a513585198280e74640aa91266eac135f7b5a87e68ff11  8bbcbda6008eaa37.compute.dxil
9e805280c9097a79d081e9218df56ac9660f6cf148090a28d4e9f9f766856360  8bbcbda6008eaa37.compute.srvs
10f14b3dcd6e2bd6032e592c4c8b6acc95a8ef26a3a82df8b2c5332021ee8d92  8bbcbda6008eaa37.compute.tsrvs
25ab63fb4a6e27a2336cdcf20c71c1b61a40fe34b6d5e8eb08112f15aafb295e  8bbcbda6008eaa37.compute.tuavs
6d555942580830294724c5e52a726c1398b801bef1c765305379e76c912960d9  8cb27ccf2d50c606.compute.cbvs
b6d3fc078344289e8d6e15e5b2f2fbb07ce8c075b0e8a387542cdd12a266d1cc  8cb27ccf2d50c606.compute.dxil
36d1efaa84b8e2ef46a8ca1c8437ddb6e8711148168fefc756c44af293c59a0f  8cb27ccf2d50c606.compute.srvs
0d564b2ea6e433fe9af70367ed30f90c713838604ec9300f7ed45b6803117217  8cb27ccf2d50c606.compute.tsrvs
b8ab0ff4fa63e2650b2b13a967cbf53ed2cf2cb13af8bd2f34f6d94c610c4741  8cb27ccf2d50c606.compute.tuavs
5d373670e922246c49b846d7aceb607b84d1523874e9d18490f5b2512967c0fe  8e5d070d8d4793ea.compute.dxil
e015b0b586be0d04af7dc5b7ca47a604dda085d17eebb0e0d463b54efbbc4a77  8e5d070d8d4793ea.compute.views
345fa5dd04851836064f9208708972c353bb03f09e9caa261c5c6cca685535c5  90f66a7ce8cd6085.compute.cbvs
f83ef314ddc11db81e6c8b75b6dd7d1255217a2f887e7af8756f1f3e14b36cc5  90f66a7ce8cd6085.compute.dxil
a2fba2f62a78a53c500d4d3b7695852aca7515d2c074c1e3df1326e7ff6cfc98  90f66a7ce8cd6085.compute.srvs
74ad7e4b1035edc08855414042e1377e95fb1aef5379b22140936a941a1fc20e  90f66a7ce8cd6085.compute.tsrvs
29db8735e8efeea26f4a7cef324899070ce897020ea969f261b477f86432f41a  90f66a7ce8cd6085.compute.tuavs
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  915ed81ea580a276.compute.cbvs
91d1fdc1ae8eb68445fe5f35ce266e602df0b1d53aae4254137e5911a0006010  915ed81ea580a276.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  915ed81ea580a276.compute.srvs
ad0b591fa1eb8b0f75a72dff02d06ee794035672ff8a90c5fa69dd0bca48e345  915ed81ea580a276.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  915ed81ea580a276.compute.tuavs
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  919bafe017d59512.compute.cbvs
160658270735ad8eddf909580e7ec95464bb52603679d9a2d9784e11c5281486  919bafe017d59512.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  919bafe017d59512.compute.srvs
ad0b591fa1eb8b0f75a72dff02d06ee794035672ff8a90c5fa69dd0bca48e345  919bafe017d59512.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  919bafe017d59512.compute.tuavs
6168e3b31dc338c4987d4f8dee50f03a7c205414853d20e56533701a7ee62da1  922e1d0ee1e19a85.compute.cbvs
49c71d29c42decf98836b1eb0edd126fc473b357e1fde19868166a9bb55de594  922e1d0ee1e19a85.compute.dxil
38133f3d8f492499594209d9342c850e91ad10ddc40db9e98cc5cc2841c98869  922e1d0ee1e19a85.compute.srvs
527108cf2d0e2b5cd7c47fed46e4c1c70487da3bc748412c3b1b7f58b06399cb  922e1d0ee1e19a85.compute.tsrvs
7b83b680b2623ae6ce9430bd1c67eed21dd3e2ec5969896cd58662f4d4821a4e  922e1d0ee1e19a85.compute.tuavs
3c430989aace01a84b125431d5681badf04a48e0f3bc2b7334064eb8cfb37b72  926c46bab3b86bd6.compute.dxil
f6a18ec0bbb2953207457cc2e9c29839d015702d8ac50a50d4323b4e7b90d7a5  940c2635dc1312f4.compute.cbvs
a51006becc1e6ade02297fd20beb8a7ce7adaf023b61b0d8f695f03919122e55  940c2635dc1312f4.compute.dxil
ec06d1c1466bb8cc5bfb3f3a3bd685288bb1825330e5c2e645a31b1ace71555b  940c2635dc1312f4.compute.srvs
df55959b639161038126d970cbce83c31a6d7a0c7df551c5c280b2dbabacdbdc  940c2635dc1312f4.compute.tsrvs
064060028e2014ad8e0afdf2bb4c95afc4dfad25ff0b39b7acfaa0becb24d94d  940c2635dc1312f4.compute.tuavs
8de0eb51ea9f26e480372046337db0ebbd893dda70c0551a34f4db8772f86494  96ccb14ef981fd85.compute.dxil
9149dad9066035885aa97213f3d0e42ce5d48ee798a0b89686e8ae928f9842b6  96ccb14ef981fd85.compute.interface
02ce8ca6372d63d428ff9e2c26f447514c62137041c8e04a74a7b89f24681280  96ccb14ef981fd85.compute.views
e66a81bddfeeaa03b1f306afc8d85043d3e886b9a8871f6d2c6c8ead0689f6a9  9701445db7a7e2f9.compute.dxil
9294c3485e21560c4508dea3087131c787e67404b244c06a5b22f47a2e2c266e  9701445db7a7e2f9.compute.views
7237a6cac3b4d7d927207964a02e02f70294377366b7ab6f8aa2fa8d57e50bf3  982f3cccd5c04294.compute.cbvs
fbd5770806d92ef282da11b6c8f6c3abccf2930ae703f8cafcd531924629040a  982f3cccd5c04294.compute.dxil
d9af1cf72966c0b8c41918de306111a5f1e784bf1d219512cc59159e333dcd60  982f3cccd5c04294.compute.srvs
85e76646f9467fba84446eec1235d739fb849f19e681ba86a804431060a92c66  982f3cccd5c04294.compute.tsrvs
702837344bba02899a0a398c1a2babc9ad983475b8ae1a8c5f22212c9a97887a  982f3cccd5c04294.compute.tuavs
771ad60ca9a8a793faf324c83fe6cb7e17c8ab157efb370045ca2efcf6b38787  9ac4b1d124bf5473.compute.dxil
a1d61aee22cdf8252290c2ff1b55ef5fa7d313065f90048641194412848888f3  9ac4b1d124bf5473.compute.views
b5e3887eb4417a4ab9256bb5dc77f8db6831495d0e1c3b6b5e69a68e4c5fc93e  9ad3577822ed8af2.compute.dxil
a5b50ae1e3c75ac7b9b39d26b3af426399300f4b3cb539b5d2d0cfc5dda9de51  9ad3577822ed8af2.compute.views
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  9c6637ef8c1f1d96.compute.cbvs
9f757256bcebd843ebea0887c457d2e75475e7c3bc0be5e54dedf3c542beb643  9c6637ef8c1f1d96.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  9c6637ef8c1f1d96.compute.srvs
0c36c102c50ff9c1e5ab7430ff6c695ee0589454889cfd642f6ba03d1da4810b  9c6637ef8c1f1d96.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  9c6637ef8c1f1d96.compute.tuavs
39a1bd3324b1ba07b96b1bfc069313e82aaba975e870027e682846daaa13bda1  9d1d228b02e56a96.compute.dxil
70b85e3682abffb7e2afe04718ea78eeadbf78c5f7635c23614e55633b88a0b5  a10179ab7eda0dc3.compute.dxil
b46d39629aecabbb7ba0e8c1bc0d2e951391d066636b614b6d980a168f943efe  a1b20bc47e3c9597.compute.dxil
da9e937f22ae0d36e37f3c0269be7a1b117fc06308eb9a8ca7c96c852d722842  a1b20bc47e3c9597.compute.views
137fb01372d10cba41ab9a55e625188f0c4c7a9b78bca747c21e0df4fb8fc420  a1bf269d5b19f025.compute.dxil
e9824eed406c57bf1fdf534ec2b9eec782ca1053040653badf800a91ea6667b2  a25ed0e3d4d521ba.compute.dxil
1291679f57035327ba286a46fd7c16853991a33bc721b3721653a3efeb1de955  a41f0b553a07e79d.compute.dxil
b89462b632de3dfdbd2ce1eaf51ec9c988575c5ef64745a1d6b38cfdbbcecb87  a41f0b553a07e79d.compute.views
09c04ff8611bc3c59e548f1d765cd34c1f572036132669aa66297b0df880e1ff  a74a0746279f960d.compute.dxil
bcb0bcdc4b73fb4cfd9268c1a4de907394b922de990cf7bafa27958d8b8115fb  a74a0746279f960d.compute.views
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  a76402b7158613cf.compute.cbvs
1da476e90a4f21e47f715b7c9138697e5bedecf7fc9d0f9434d96b22c0b38a3f  a76402b7158613cf.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  a76402b7158613cf.compute.srvs
ed26165d357b465077cd5c5ab6edc4b1f0bb982432f8d2f305f494dd9ae59f4b  a76402b7158613cf.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  a76402b7158613cf.compute.tuavs
72ccbe68966be4de78f26cb19f94b992a4648241700f5be5eb39df271a4dc6d1  a96bb7e19625fc8d.compute.dxil
d978574555e3679ccebc4ad9a757836aa928804ee483191085be7b8ec2065361  a96bb7e19625fc8d.compute.views
f06f5e535d064840570c2eb52a398e454b11e793d8afc136f2861475eab1b92f  a9a0b814cd938ec0.pixel.cbvs
616c0438010edade146b9e327cedf2222549575cecd5da1a50c10e1a811ff4f8  a9a0b814cd938ec0.pixel.dxil
f32d0c9b065e24fb0035f1e40ac976b41a4aff21122a3bd2d400dec820b7482f  a9a0b814cd938ec0.pixel.srvs
048f44e4e8b6219e514a90a90f9bd90e101eabf856fda9280d54e329732d1bbb  a9a0b814cd938ec0.pixel.tsrvs
2b9ac74ef09d50dcdf050e4d08c54eeb1cbff66964a56e144bdb9878eb86071b  aeb93e0888250bd3.compute.dxil
bcb0bcdc4b73fb4cfd9268c1a4de907394b922de990cf7bafa27958d8b8115fb  aeb93e0888250bd3.compute.views
3ad7cc0fd3a05b143e66f68b75913da87566c7a8cd6ae5fcee9fc8d99f478514  afeea48bbb9913ad.compute.dxil
b21b165b9ca974373b70c08573c38ce8457925dccc9e2b7d36a4f23a2dbba610  afeea48bbb9913ad.compute.views
de7447c3287fa43c0e9e31813ea7f7c619186d136fc0f6cfd69abcbf8752500d  b0f711280e298008.compute.dxil
eafd915b372154891e8a8972b04dd6ad5ade03ee151a2ce4d497f86f660d15cb  b0f711280e298008.compute.views
ee8235bac8ffa540313928b23fe373c9fdc2225ad6767073af8bc994cb8c0ce1  b1317a69b11072be.compute.dxil
843b3e8bf17ecefe03b2c924062e2ce6f591178dd87d1acf4bc9413b466802b9  b1e1f8b58b12a8bb.compute.dxil
75620c505692974a7fe088f78f4034db307c7ccb823477555afd0804a35258d6  b1e1f8b58b12a8bb.compute.views
7c37c5496d8eca61f9398d45dd279e063c083f6cfe0b780962aaa5a8f2527087  b1eb5db361c10621.compute.dxil
2204be1eebe32b4aa762f8028c9c906e9aeaca849a442a4488bf58da2424ef52  b2b1ea29bc3987db.compute.cbvs
be2cd72edbf4800a98fad8b66ed7fe9419b26c90835cf779c01ecea35c2d99fc  b2b1ea29bc3987db.compute.dxil
f089d7107dedb810da9165aec6fa4207ffb8e428bff8ccc59a83bfb9d5ac3da5  b2b1ea29bc3987db.compute.srvs
e279ca82b2d64a9810ae4f765729a9c17c9066bb51e725f0107842ec69c976b2  b2b1ea29bc3987db.compute.tsrvs
70c151e1d8381428e54fbac5ae0001c00714f4b65e0f91c3e6ad944a8a6ca32f  b2b1ea29bc3987db.compute.tuavs
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  b3077d23eaff71b8.compute.cbvs
9e8b4c30cc6652c22753ff0a81da388d799ee03014e135d676673e61b7a16b55  b3077d23eaff71b8.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  b3077d23eaff71b8.compute.srvs
c1e45b0133882e7805b9b6d9732da96a5f7106a64441841644b786c9187b31ae  b3077d23eaff71b8.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  b3077d23eaff71b8.compute.tuavs
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  b4939788e50c1ed7.compute.cbvs
a7e83dc8c3d5be68bddcb655e00fdc1f46952716442d3d9e7cd28ada43d81c08  b4939788e50c1ed7.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  b4939788e50c1ed7.compute.srvs
bcb8dae965b5143fdf760f4f8fe3a56da193ef0fb264342463f4403a2ca5fc84  b4939788e50c1ed7.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  b4939788e50c1ed7.compute.tuavs
6613edc6ee0adcba29df9c042d2b33160763d55b72479a015011a277d4caf240  b58eb3ca6ee46427.compute.dxil
ef51106a7e4d434224cbc6ca94d441c1a76a22c0bbd2acdf470e68788b80bc46  b58eb3ca6ee46427.compute.views
25fad1ab1456768fc2c18bc4e61ee03649a9c4b672d8fcb7abbf1783de2d88f9  b8f3f7979d6bbc50.compute.dxil
2fd9bd4d7a58b80838af3304737f12a5adb18c7232322408ad27868a4bfae676  b96880482a17f632.compute.dxil
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  bba90b2f0ff2eada.compute.cbvs
6ea8d12261b69765f63e209b9723679b0461a064b0707ef93fc47cb787e5e0f7  bba90b2f0ff2eada.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  bba90b2f0ff2eada.compute.srvs
d6316efc3238adcd5e87e30ba7586ad48f93f0d8322547b3d0752ce21aa5378f  bba90b2f0ff2eada.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  bba90b2f0ff2eada.compute.tuavs
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  bc6ca78d5425c179.compute.cbvs
ccb43fe5daf79958ec8b99523a334ef216b1e16c8b77842388b51600f08e5365  bc6ca78d5425c179.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  bc6ca78d5425c179.compute.srvs
d6316efc3238adcd5e87e30ba7586ad48f93f0d8322547b3d0752ce21aa5378f  bc6ca78d5425c179.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  bc6ca78d5425c179.compute.tuavs
27956a425722c1558879fc36b33493a3936a8941f30bbc03adf9cbf6ee109ebd  be1e7049f0bd75d0.compute.dxil
a7ba78180833b496085a59299d7b3cc6f94ac833f6e0676cba60761ab9b0f0a4  be1e7049f0bd75d0.compute.views
8cffc939e1c54aee8f564c9d212e88521498d306fe140717c2ba742eea685ac9  be59cd593738e557.compute.dxil
a6f86a0caa0f06a5f343daaf510f43aaa47d851f916d8b4c769691174ccdc96a  be59cd593738e557.compute.views
88024c2f34cd269521cd9f6b76403ea448df1c4675dadba427fa7fc65e613e58  be6ce5d849d51127.compute.cbvs
d67527e4d64f1de016b8250624c1a900ed55f498cdbb574548cb2fa964f7435f  be6ce5d849d51127.compute.dxil
2036e715f389fdff14af835c5d2502c28f61218f92ce29880e64fda41ed4a205  be6ce5d849d51127.compute.srvs
42003ae517c62ff75df84d540b084114a0a7d7ce12e1932b90d00ddb55ba0701  be6ce5d849d51127.compute.tsrvs
4f284ecef2fdaa88be9fc2cca21aa9cad99e32ac7ac708cc50420be286bddd33  be6ce5d849d51127.compute.tuavs
1023a9c014f086d5907f42c4c0a163c898d5c19f8e970ed865c1cc837ccd16fd  c07823591d4c66c0.compute.dxil
8789c1873ec8883a9be0c8d510f79c37eadb5e5a882ec5361b36b082511e04e6  c2d3fdeffa839418.compute.dxil
88de9a33971c12d67111e4393dc358d1195a679b488dc97f37f0bbd1c95dbfc3  c2d3fdeffa839418.compute.views
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  c33149466b5352ed.compute.cbvs
7e20d7e291cccc40cfb9c855243259cb2a7b9d203acaa35cf06648ff129dc7d3  c33149466b5352ed.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  c33149466b5352ed.compute.srvs
bcb8dae965b5143fdf760f4f8fe3a56da193ef0fb264342463f4403a2ca5fc84  c33149466b5352ed.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  c33149466b5352ed.compute.tuavs
dc24a4bba3c202483fc2753fc00ffdaafe65b8f95b5f1a76afe3aa12badc02a3  c3f65a5eb6b8cbb3.pixel.dxil
3c5890bb1cd0fcee08211bf8da4ccb30eff90f8bf296588bb47ae43c5b9972f9  c4183d3cbee28e8e.compute.dxil
27956a425722c1558879fc36b33493a3936a8941f30bbc03adf9cbf6ee109ebd  c44697c4f620d86e.compute.dxil
a7ba78180833b496085a59299d7b3cc6f94ac833f6e0676cba60761ab9b0f0a4  c44697c4f620d86e.compute.views
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  c7feccae4e01e454.compute.cbvs
b80ecb211c08324b9be60b597dbbfa877c75f2638af004c55527f8cad4082bad  c7feccae4e01e454.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  c7feccae4e01e454.compute.srvs
0c1529f78e6af695d69a654e91f2cdf81d302f5fd89a6504c9f651912c335abf  c7feccae4e01e454.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  c7feccae4e01e454.compute.tuavs
7c9f1a8ab6bb4917084cd5576c46830df8729cba4e4ed305b624aac0743cceb3  ca91c1392fd098a4.compute.dxil
46791609a63699e676c3c0321528cfdd95d622ed2a736a83b06aac08afa58bde  ca91c1392fd098a4.compute.views
9769002ad14f7436cee667d8930ad2642d947b25cb34ce4d2a1df30d234ecaaf  caf96a3229145fa6.compute.dxil
090d63a6dcd101bfc55981abd0f462f12aa185a3f38498c21fdeae2e723f83c3  caf96a3229145fa6.compute.views
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  ce30cb330ef34306.compute.cbvs
229f7289e08397a2bd8ee1712f4b3f9e7583933bb1a221e976e5bbb22e59ed7b  ce30cb330ef34306.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  ce30cb330ef34306.compute.srvs
32b74951ee68ea5772cf6e408152a8d8d04d392c7bb915b3b94f3b7de3d73f8e  ce30cb330ef34306.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  ce30cb330ef34306.compute.tuavs
ba243058a6c4d6b6089d907252b9a36dece4fe0b92f0f396a715a9575be106fd  d3c330847c597f3c.compute.dxil
9f103971dbb5b1bb76dbf4e27103a393e36a8039e439bb2e90fb9495bea9717d  d50c03da6d935d87.compute.dxil
501409ad5b1e97399fdf86c1b163e9cfd5fd8c057c6bcae949a1ae6108e5b6ee  d50c03da6d935d87.compute.views
7c9f1a8ab6bb4917084cd5576c46830df8729cba4e4ed305b624aac0743cceb3  d5f6125b52723fc9.compute.dxil
fca72df707d143ab68051297672ab981236d9b47b4ecd957cb1e6ed585835d76  d5f6125b52723fc9.compute.views
a827029ca6f8d02de5772995a7e3700dc4053cee21ff5c8ae8a0b7b8116c21c9  d72397c79be4bd1a.compute.dxil
7237a6cac3b4d7d927207964a02e02f70294377366b7ab6f8aa2fa8d57e50bf3  d9978c76c746d809.compute.cbvs
42546342c319f6a37b9b65419bb816f1bc658400b1214863d7c0d306e0c938a4  d9978c76c746d809.compute.dxil
e0f903cb666d6e0ebf79b6a69468604c056a997ad2409c6177cdf5da9a2f09e7  d9978c76c746d809.compute.srvs
6d0c762541db587339746cc6c781d36b8fa8b1213ca5fbdc34f0d90719f35da2  d9978c76c746d809.compute.tsrvs
2e122f1de3ef345a1f185532a6815f92e2c40a8051f8d6ad904c572962df7101  d9978c76c746d809.compute.tuavs
ad3a8943f70cfb66cc041187fcc612d2ebd2b9331f865dea86db1773ee1b7fe9  d9fcb8a4425fc59b.pixel.cbvs
9106ada74a3d547ebe3b53f55775c2043ec5663a71ca0fa6c2bcaefb4584b13f  d9fcb8a4425fc59b.pixel.dxil
5d3c5b470054bbec44c658e71f2b6deda7845e99edd547ea488a8bc5de806cb2  d9fcb8a4425fc59b.pixel.srvs
72139968fe66471b8593fb362617e3c3e054497be57673a9c1da3249a7a8806e  d9fcb8a4425fc59b.pixel.tsrvs
397f79fa58fa61ee221eb63513702450fab4b826bbf695b168e94e2c9034fd33  db18772fff8e2c62.compute.cbvs
ecb6c53bfe2dd632ba755b40cdc21cc3caceaee5b561ef108cac229264dd1f55  db18772fff8e2c62.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  db18772fff8e2c62.compute.srvs
0c36c102c50ff9c1e5ab7430ff6c695ee0589454889cfd642f6ba03d1da4810b  db18772fff8e2c62.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  db18772fff8e2c62.compute.tuavs
a40363b69dfaf47a6dc38a2aa930cf25cc5a171727a9ece8df4a0c69a347a7e4  dbdbf36298727135.compute.dxil
d2a68657eb4e9b034a15b8ee5a6249cd0091ae5d1397d9613e65cc39f8b919e8  dbdbf36298727135.compute.interface
8fc2be7d727c1305401f3636e2af3d63c8bbddba60f74ee2bd6022b780596d08  dbdbf36298727135.compute.views
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  dd1a1a8167ae636e.compute.cbvs
a53a69ace990ebb0e76fa4c16545345fc4b1aba10179dc511716329123a982a9  dd1a1a8167ae636e.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  dd1a1a8167ae636e.compute.srvs
0c1529f78e6af695d69a654e91f2cdf81d302f5fd89a6504c9f651912c335abf  dd1a1a8167ae636e.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  dd1a1a8167ae636e.compute.tuavs
ddf375ee3f039a585e267ba56204ee33c18423a415499c59eedb46cfc5f16ee0  df11dcd012cd7382.compute.cbvs
90501234a336bd4c12f06d72b0d7e5676a522dd722b97ebd9bc1346fcb0ce01f  df11dcd012cd7382.compute.dxil
1108d7b28f04d643400a6fd69f319382a3fba0fb46962a9fc45e06a72d8cd978  df11dcd012cd7382.compute.srvs
e4b16fd56086691bcc7d005026b15cd05cc56d6d6e433f1254f3673ba3e6d2a1  df11dcd012cd7382.compute.tsrvs
40fd86a0086deb3e08908a7da85ff7559f6f6a003d2cbedea4be34fc8e684e1a  df11dcd012cd7382.compute.tuavs
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  df3aef23e6df0b24.compute.cbvs
c5bf2c8a264759572c57dcb5c968143607da0bc2708b0712a3eb15ca921e6644  df3aef23e6df0b24.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  df3aef23e6df0b24.compute.srvs
c1e45b0133882e7805b9b6d9732da96a5f7106a64441841644b786c9187b31ae  df3aef23e6df0b24.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  df3aef23e6df0b24.compute.tuavs
8d6546187852f99874b7e4a0416eae2c608726e002443471658df3b4019e60c0  e4a9f58e3acfcf7b.compute.dxil
81db4f248b7f68385e31ab3e87098912eaf299f7d8d7201aeb279c0c01b92e48  e4a9f58e3acfcf7b.compute.interface
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  e5008781a83e9e6d.compute.cbvs
8739cc9b75d48374d6e8ffdc3236f6b1823d35ba2de43c252ca580e456ba8c7d  e5008781a83e9e6d.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  e5008781a83e9e6d.compute.srvs
32b74951ee68ea5772cf6e408152a8d8d04d392c7bb915b3b94f3b7de3d73f8e  e5008781a83e9e6d.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  e5008781a83e9e6d.compute.tuavs
58bf2ea144050d057f2a7f6c78520e77d609faf4c3127653f4380a5bc7e95aa5  e8c962358d862e3f.compute.dxil
35c0ff6f8ec48a7eb8fa82281441a835a5da5e3095049ff4802b1bd0411a3c0f  e8c962358d862e3f.compute.views
f6b59ce81757ed564408728c0b44ec70558c9c95d13feff9944e6f8c59222c1e  e9c39e7efe3c508d.compute.dxil
c30c2ad58a1892e8745c9b3f8c02b47004a3c4ed7c2d766a2a948559c3a151b7  e9c39e7efe3c508d.compute.views
2b87107db60cf563e7187a483eefb7d761627f97006e88dc28304a82c062ba68  eae3498e6553afa8.compute.dxil
314d9424dc424045974061580182b53fa41487d674ff37d192e66fe2c9c38892  ecbdc68c0c21db6f.compute.dxil
7a8e70a38a53f02530e69ccf6740e7aa34bc81e45ce073cde18b4bbbfd665835  ede59e0c382bd4d9.compute.cbvs
5b7bbc54ae3150c82a314fad8afde80878060ee21e70f89635c49dce1af3bfc6  ede59e0c382bd4d9.compute.dxil
73ddaf419d8614efc7b8b7690da6a3e6784afd04366b391c9ee6d6f1e85489af  ede59e0c382bd4d9.compute.srvs
c1e45b0133882e7805b9b6d9732da96a5f7106a64441841644b786c9187b31ae  ede59e0c382bd4d9.compute.tsrvs
e55b98701aaf3fe8bb7a6899af7dd259c6a339a86ce35e11db134f703a9bbb72  ede59e0c382bd4d9.compute.tuavs
213ce2daed189219d4f5a3b143db0521c515bdc5a4b93d84a8658a912d971a05  f0c91b4d2578f5bf.compute.cbvs
0392a97d2b718da2c070a0ded9e545ed278616b35313392d99f0b078f2b0a1d7  f0c91b4d2578f5bf.compute.dxil
c8b6ec191632cfbd71d9af936c598ad188aee49defd83695e8032b18fe970e7a  f0c91b4d2578f5bf.compute.srvs
ca9081bc46269143b3da59970dea61563e7bf9a0a59e3d0ddcb28be1d981d628  f0c91b4d2578f5bf.compute.tsrvs
8066f333027e7747c5b810ea9d7d1fad9492fb1ead76e86a56804ad6fc4e2e15  f0c91b4d2578f5bf.compute.tuavs
6a07d839555219bafc0e429f17021c01e727cb0c2a5510b6ab691e0678405b05  f22a76fcb967ee59.compute.dxil
1565712af5fdb73179514b98d63cd0c099867ed5b3f7ba0074bb244fef00bc7f  f22a76fcb967ee59.compute.views
33fce96b0c054c9d1f43d0d3d04814a18ed43ac88250e75a38059279d0639133  f607780aa8e502d0.compute.dxil
9ced871622a18c9f3ea08c9330a322e39c6338052072515118bb25d2cbbc5022  f607780aa8e502d0.compute.views
29ad94593890c8afe97669626943eeb07f59826ede249d56146667b2446dd923  f656e96a62bb116b.compute.dxil
4b3bd30493f945082e3d939a41cbc48df9bb8498baca0d91b9f010b3fbe33645  f656e96a62bb116b.compute.views
7357a5d9a47e6cac913560451a0b63c9aaaa88b9caeab0f420ad92e5253cd625  f76abe011ea678b3.compute.dxil
26b560e741df596114dc81cf5b8374f3226443172b716a143579ac6824868618  f76abe011ea678b3.compute.views
b4019e2461185d53154074d2b7aaec26c194260e14a7051e979f67008f4bffa1  fb515ca95d694c18.compute.dxil
e25e31d21f0e1432138beb36c2fafd4605bbf469c2bfb2d85e0fae2eb1c5e25d  fb515ca95d694c18.compute.views
b792b2ad83caa9ca6d8cb98a31b7112453133d1184161a3279f2fc142d4ab46d  fd46520032208bed.compute.cbvs
b38c3fe32fbb7b62cef90e50f97a02b9261be918b8b776b2528afb5c4e2a7d5a  fd46520032208bed.compute.dxil
6f3fc3ce33f4d53f94baa0359b6ed945bf0bd5c2f515ef490a3463d1e31d3a12  fd46520032208bed.compute.srvs
0b922226acaa5460cde1a30e78af764fea8898d56209d42c16d144cff4085904  fd46520032208bed.compute.tsrvs
f70e38d949b92efb11134e63250dca95f9fedfe872ed872a490c653a4e38b42e  fd46520032208bed.compute.tuavs
8f8c7ae9b8c26007cad4cd7ea9ff2737f7b79b86c25e232ad840804e6f0b54e9  ffd9788ba9fec033.compute.dxil
c0ef0cc6c2cfc7f986b51f9eb8686889e66981e27eb6959a2fd0b0cc732f6488  ffd9788ba9fec033.compute.views
b6c24a376807276cc34813b1553979ceb4e0f41c9370dbc07b6a45945fb0449e  nvidia-od/191ecaed66eea3b1.compute.dxil";
