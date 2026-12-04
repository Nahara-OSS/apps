use std::{
    env,
    error::Error,
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};
use zip::ZipArchive;

const ASSETS: &[Asset] = &[Asset {
    url: "https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip",
    sha256: "9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e",
    transform: AssetTransform::ExtractZip(&[ExtractZipEntry {
        src: "InterVariable.ttf",
        dst: "fonts/inter.ttf",
    }]),
}];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is not set");
    let out_dir = PathBuf::from(out_dir);

    for entry in ASSETS {
        entry
            .download(&out_dir)
            .expect(&format!("failed to download {}", entry.url).into_boxed_str());
    }
}

fn sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();

    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

struct Asset {
    url: &'static str,
    sha256: &'static str,
    transform: AssetTransform,
}

impl Asset {
    fn download(&self, out_dir: &Path) -> Result<(), Box<dyn Error>> {
        let url = self.url;
        let content = ureq::get(url)
            .call()?
            .into_body()
            .with_config()
            .limit(40_000_000)
            .read_to_vec()?;
        let hash = sha256(&content);
        assert_eq!(
            self.sha256,
            hash.to_ascii_lowercase(),
            "sha256 mismatch for {url}"
        );
        self.transform.transform(content, out_dir)
    }
}

enum AssetTransform {
    #[allow(dead_code)]
    Save(&'static str),
    ExtractZip(&'static [ExtractZipEntry]),
}

struct ExtractZipEntry {
    src: &'static str,
    dst: &'static str,
}

impl AssetTransform {
    fn transform(&self, content: Vec<u8>, out_dir: &Path) -> Result<(), Box<dyn Error>> {
        match self {
            AssetTransform::Save(rel_path) => {
                let abs_path = out_dir.join(rel_path);

                if let Some(parent) = abs_path.parent() {
                    fs::create_dir_all(parent)?;
                }

                fs::write(abs_path, content)?;
                Ok(())
            }

            AssetTransform::ExtractZip(entries) => {
                let mut archive = ZipArchive::new(Cursor::new(content))?;

                for ExtractZipEntry { src, dst } in entries.iter() {
                    let mut file = archive.by_name(src)?;
                    let mut content = Vec::<u8>::with_capacity(file.size() as usize);
                    file.read_to_end(&mut content)?;
                    let abs_path = out_dir.join(dst);

                    if let Some(parent) = abs_path.parent() {
                        fs::create_dir_all(parent)?;
                    }

                    fs::write(abs_path, content)?;
                }

                Ok(())
            }

            #[allow(unreachable_patterns)]
            _ => Ok(()),
        }
    }
}
