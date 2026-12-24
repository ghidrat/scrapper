use base64::prelude::{Engine as _, BASE64_STANDARD};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::{env, fs, io};

const folhas: [&str; 6] = ["base", "pecas", "login", "lista", "folha", "fim"];
const crt: [&str; 6] = [
    "/NODEFAULTLIB:msvcrt.lib",
    "/NODEFAULTLIB:vcruntime.lib",
    "/NODEFAULTLIB:libucrt.lib",
    "/DEFAULTLIB:libcmt.lib",
    "/DEFAULTLIB:libvcruntime.lib",
    "/DEFAULTLIB:ucrt.lib",
];

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=arte");
    println!("cargo:rerun-if-changed=ui");
    for lib in crt {
        println!("cargo:rustc-link-arg={lib}");
    }

    let html = fs::read_to_string("ui/index.html")?
        .replace("{{css}}", &css()?)
        .replace("{{arte}}", &arte()?)
        .replace("{{js}}", &js()?);
    let saida = env::var("OUT_DIR").expect("OUT_DIR");
    fs::write(Path::new(&saida).join("page.html"), html)?;

    winresource::WindowsResource::new()
        .set_icon("arte/scrapper.ico")
        .set("FileDescription", "Scrapper")
        .set("ProductName", "Scrapper")
        .compile()
}

fn css() -> io::Result<String> {
    let mut css = String::new();
    for folha in folhas {
        css += &fs::read_to_string(format!("ui/css/{folha}.css"))?;
    }
    for fonte in arquivos("ui/fontes", "woff2")? {
        css = css.replace(
            &format!("../fontes/{}", nome(&fonte)),
            &url("font/woff2", &fs::read(&fonte)?),
        );
    }
    Ok(css)
}

fn arte() -> io::Result<String> {
    let mut badges = Map::new();
    for svg in arquivos("arte/badges", "svg")? {
        let id = nome(&svg).trim_end_matches(".svg").to_string();
        badges.insert(id, Value::String(fs::read_to_string(&svg)?));
    }
    Ok(Value::Object(badges).to_string().replace('<', "\\u003c"))
}

fn js() -> io::Result<String> {
    let mut imports = Map::new();
    for arq in arquivos("ui/js", "js")? {
        let nome = nome(&arq);
        let js = format!("{}\n//# sourceURL={nome}\n", fs::read_to_string(&arq)?);
        imports.insert(nome, Value::String(url("text/javascript", js.as_bytes())));
    }
    Ok(json!({ "imports": imports }).to_string())
}

fn arquivos(pasta: &str, ext: &str) -> io::Result<Vec<PathBuf>> {
    let mut lista = Vec::new();
    for item in fs::read_dir(pasta)? {
        let arq = item?.path();
        if arq.extension().is_some_and(|e| e == ext) {
            lista.push(arq);
        }
    }
    Ok(lista)
}

fn nome(arq: &Path) -> String {
    arq.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn url(tipo: &str, bytes: &[u8]) -> String {
    format!("data:{tipo};base64,{}", BASE64_STANDARD.encode(bytes))
}
