import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const config = JSON.parse(
  readFileSync(join(projectRoot, "src-tauri/tauri.conf.json"), "utf8"),
);

if (process.platform !== "linux" || process.arch !== "x64") {
  throw new Error("El manifiesto configurado actualmente es solo para Linux x86_64.");
}

const version = config.version;
const appImageName = `${config.productName}_${version}_amd64.AppImage`;
const appImageDir = join(
  projectRoot,
  "src-tauri/target/release/bundle/appimage",
);
const signaturePath = join(appImageDir, `${appImageName}.sig`);
const outputPath = join(appImageDir, "clipvault-update.json");

if (!existsSync(join(appImageDir, appImageName))) {
  throw new Error(`No se encontró el AppImage firmado: ${join(appImageDir, appImageName)}`);
}

if (!existsSync(signaturePath)) {
  throw new Error(
    `No se encontró ${signaturePath}. Compila usando TAURI_SIGNING_PRIVATE_KEY.`,
  );
}

const notes =
  process.argv.slice(2).join(" ").trim() || `ClipVault Local ${version}`;
const manifest = {
  version,
  notes,
  pub_date: new Date().toISOString(),
  platforms: {
    "linux-x86_64": {
      signature: readFileSync(signaturePath, "utf8").trim(),
      url: `https://github.com/DaniDev-19/Rust-Project/releases/download/v${version}/${appImageName}`,
    },
  },
};

writeFileSync(outputPath, `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`Manifiesto de actualización creado: ${outputPath}`);
