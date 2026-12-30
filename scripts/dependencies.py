"""Regenerate the optional procurement catalogue in Cargo.toml."""
from pathlib import Path
import tomllib

groups = {
    "graphics": """bevy wgpu naga egui eframe iced image imageproc gif png tiff
    jpeg-decoder webp resvg usvg tiny-skia fontdue cosmic-text
    plotters palette pixels winit glutin glium ash vulkano three-d kiss3d
    ratatui crossterm minifb macroquad""",
    "cloud": """aws-config aws-sdk-s3 aws-sdk-sqs aws-sdk-dynamodb aws-sdk-lambda
    aws-sdk-cloudwatch aws-sdk-ec2 aws-sdk-iam aws-sdk-rds aws-sdk-sns aws-sdk-sts
    azure_core object_store google-cloud-storage kube k8s-openapi bollard
    openssh ssh2 redis lapin async-nats pulsar rdkafka mongodb sqlx diesel
    tokio-postgres deadpool-postgres sea-orm surrealdb""",
    "internet": """actix-web axum rocket warp tower tower-http hyper reqwest ureq
    surf async-std tokio futures smol hyper-util http http-body url mime cookie
    scraper ammonia html5ever kuchiki lol_html feed-rs reqwest-middleware
    tonic prost quinn h3 libp2p tungstenite tokio-tungstenite graphql_client
    async-graphql lettre trust-dns-resolver octocrab serenity teloxide""",
    "science": """polars datafusion parquet arrow ndarray nalgebra glam num
    num-bigint num-complex num-rational statrs rand rand_distr petgraph
    pathfinding geo geojson geozero proj4rs rstar delaunator sprs rustfft
    realfft faer linfa smartcore candle-core candle-nn burn tract-onnx
    tokenizers hf-hub fastembed text-splitter tiktoken-rs""",
    "bureaucracy": """tracing tracing-subscriber log env_logger fern slog
    opentelemetry opentelemetry_sdk prometheus metrics sentry color-eyre
    thiserror miette config dotenvy directories glob walkdir ignore regex
    fancy-regex pest nom chumsky syn quote proc-macro2 prettyplease
    handlebars tera minijinja pulldown-cmark comrak typst typst-pdf
    printpdf lopdf calamine rust_xlsxwriter quick-xml zip tar bzip2 xz2
    notify sysinfo dialoguer rustyline console""",
    "runtime": """wasmtime wasmtime-wasi wasmer wasmparser wat mlua rhai
    boa_engine wasm-encoder pyo3 jni wasm-bindgen web-sys nix libc windows
    crossbeam parking_lot dashmap arc-swap flume async-channel async-lock
    async-trait smallvec arrayvec bytes slotmap bitvec indexmap hashbrown
    im lru moka bumpalo once_cell pin-project""",
}

path = Path("Cargo.toml")
marker = "# Procurement catalogue"
base = path.read_text().split(marker)[0].rstrip()
lines = [base, "", marker, "[features]", 'default = []',
         'enterprise = [' + ', '.join(f'"{k}"' for k in groups) + ']']
for group, names in groups.items():
    lines.append(f"{group} = [")
    lines.extend(f'    "dep:{name}",' for name in names.split())
    lines.append("]")
# Keep the optional versions reproducible even if the lockfile is regenerated.
packages = tomllib.loads(Path("Cargo.lock").read_text())["package"]
root = next(p for p in packages if p["name"] == "superduperhyperfastllm")
versions = {p["name"]: p["version"] for p in packages}
for dep in root["dependencies"]:
    if " " in dep:
        name, version, *_ = dep.split()
        versions[name] = version
for names in groups.values():
    for name in names.split():
        lines.extend(["", f"[dependencies.{name}]", f'version = "={versions[name].split("+")[0]}"', "optional = true"])
        if name == "k8s-openapi":
            lines.append('features = ["latest"]')
path.write_text("\n".join(lines) + "\n")
