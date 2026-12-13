const PRESETS = {
  "full-performance": {
    label: "Full Performance",
    metrics: [
      ["Render Distance", "6 chunks"],
      ["Simulation Distance", "5 chunks"],
      ["Clouds", "Off"],
      ["Particles", "Minimal"],
      ["Biome Blend", "Off"],
      ["Mipmap Levels", "0"],
      ["Entity Distance", "50%"],
      ["Cutout Leaves", "Off"],
      ["LOD Distance", "Off"],
      ["Opaque Ice", "On"],
      ["Resolution Scale", "75%"],
      ["Anti-Aliasing", "Off"],
      ["GPU Culling", "Auto"],
      ["Async Entity Culling", "On"],
      ["Block-Entity Cache", "On"],
      ["Distant Plant Dither", "Off"]
    ]
  },
  performance: {
    label: "Performance",
    metrics: [
      ["Render Distance", "8 chunks"],
      ["Simulation Distance", "6 chunks"],
      ["Clouds", "Off"],
      ["Particles", "Minimal"],
      ["Biome Blend", "Off"],
      ["Mipmap Levels", "0"],
      ["Entity Distance", "50%"],
      ["Cutout Leaves", "Off"],
      ["LOD Distance", "Off"],
      ["Opaque Ice", "Off"],
      ["Resolution Scale", "100%"],
      ["Anti-Aliasing", "Off"],
      ["GPU Culling", "Auto"],
      ["Async Entity Culling", "On"],
      ["Block-Entity Cache", "On"],
      ["Distant Plant Dither", "Off"]
    ]
  },
  balanced: {
    label: "Balanced",
    metrics: [
      ["Render Distance", "12 chunks"],
      ["Simulation Distance", "8 chunks"],
      ["Clouds", "Fast"],
      ["Particles", "Decreased"],
      ["Biome Blend", "3×3"],
      ["Mipmap Levels", "2"],
      ["Entity Distance", "75%"],
      ["Cutout Leaves", "On"],
      ["LOD Distance", "Off"],
      ["Opaque Ice", "Off"],
      ["Resolution Scale", "100%"],
      ["Anti-Aliasing", "Off"],
      ["GPU Culling", "Auto"],
      ["Async Entity Culling", "On"],
      ["Block-Entity Cache", "On"],
      ["Distant Plant Dither", "Off"]
    ]
  },
  quality: {
    label: "Quality",
    metrics: [
      ["Render Distance", "16 chunks"],
      ["Simulation Distance", "12 chunks"],
      ["Clouds", "Fancy"],
      ["Particles", "All"],
      ["Biome Blend", "5×5"],
      ["Mipmap Levels", "4"],
      ["Entity Distance", "100%"],
      ["Cutout Leaves", "On"],
      ["LOD Distance", "64"],
      ["Opaque Ice", "Off"],
      ["Resolution Scale", "100%"],
      ["Anti-Aliasing", "FXAA"],
      ["GPU Culling", "Auto"],
      ["Async Entity Culling", "On"],
      ["Block-Entity Cache", "On"],
      ["Distant Plant Dither", "Off"]
    ]
  },
  ultra: {
    label: "Ultra",
    metrics: [
      ["Render Distance", "24 chunks"],
      ["Simulation Distance", "12 chunks"],
      ["Clouds", "Fancy"],
      ["Particles", "All"],
      ["Biome Blend", "7×7"],
      ["Mipmap Levels", "4"],
      ["Entity Distance", "150%"],
      ["Cutout Leaves", "On"],
      ["LOD Distance", "128"],
      ["Opaque Ice", "Off"],
      ["Resolution Scale", "100%"],
      ["Anti-Aliasing", "FXAA"],
      ["GPU Culling", "Auto"],
      ["Async Entity Culling", "On"],
      ["Block-Entity Cache", "On"],
      ["Distant Plant Dither", "On"]
    ]
  }
};

const QUICKSTART_SCRIPTS = {
  prereq: {
    title: "Step 1 — Clone v1.0.0-beta.1 & Verify Prerequisites",
    code: `git config --global core.autocrlf false
git clone https://github.com/ChroloxPC/RustxCraft.git
cd RustxCraft
git checkout v1.0.0-beta.1

rustc --version                  # expect >= 1.95.0
rustup target list --installed   # confirm x86_64-pc-windows-msvc
where.exe cl.exe                 # Visual Studio C++ x64 compiler
where.exe rc.exe                 # Windows 10/11 SDK resource tool
javac -version                   # expect JDK 25.x
python --version                 # expect Python 3.10+`
  },
  build: {
    title: "Step 2 — Windows 11 x64 MSVC Release Build & DLL Check",
    code: `$env:RUSTFLAGS = "-Zthreads=8 -C target-feature=+crt-static"

# Build CLI, Resource Preparer, and Native Rust Game Client
cargo build --release -p rustxcraft-cli -p rustxcraft-prepare
cargo build --release -p rustxcraft-game

# Build the Native GPUI Desktop Launcher
cargo build --release --manifest-path launcher/Cargo.toml --bin rustxcraft-launcher

# Verify PE x64 headers + clean Windows system-DLL imports (zero VCRUNTIME140.dll)
python tools/check_pe_arch.py x64 \`
  target\\release\\rustxcraft.exe \`
  target\\release\\rustxcraft-prepare.exe \`
  target\\release\\rustxcraft-client.exe \`
  launcher\\target\\release\\rustxcraft-launcher.exe

python tools/check_imports.py --os windows \`
  target\\release\\rustxcraft.exe \`
  target\\release\\rustxcraft-prepare.exe \`
  target\\release\\rustxcraft-client.exe \`
  launcher\\target\\release\\rustxcraft-launcher.exe`
  },
  installer: {
    title: "Step 3 — Desktop Launcher Self-Installer (Optional)",
    code: `# Rename launcher executable to activate self-installer mode
Copy-Item launcher\\target\\release\\rustxcraft-launcher.exe target\\release\\rustxcraft-launcher-setup.exe

# Quiet user-space install into %LOCALAPPDATA%\\Programs\\RustxCraft Launcher
.\\target\\release\\rustxcraft-launcher-setup.exe setup --quiet --desktop-shortcut

# Launch interactively from install directory:
& "$env:LOCALAPPDATA\\Programs\\RustxCraft Launcher\\rustxcraft-launcher.exe"

# Clean uninstall later (removes binary, registry entry, and launcher data):
# & "$env:LOCALAPPDATA\\Programs\\RustxCraft Launcher\\rustxcraft-launcher.exe" uninstall --quiet --remove-data`
  },
  bootstrap: {
    title: "Step 4 — Official Mojang Bootstrap & Java 25 Auto-Cleanup",
    code: `# Download official Mojang 26.3 client, server, libraries & assets
# Export schema-v7 rustxcraft-data.bin resources, then clean temporary JDK 25
.\\target\\release\\rustxcraft.exe bootstrap --repo-root . --cleanup-java

# Verify prepared resource integrity & inspect environment diagnostics
.\\target\\release\\rustxcraft.exe check --repo-root .
.\\target\\release\\rustxcraft.exe diagnostics

# Optional: bundle dxcompiler.dll for DirectX 12 integrated GPUs
# python tools/ci/fetch_dxc.py target\\release`
  },
  offline: {
    title: "Step 5 — Offline Profile (Single-Player, LAN & online-mode=false)",
    code: `# Create an explicit offline profile and connect cleanly without spoofing MSA auth
.\\target\\release\\rustxcraft.exe account add-offline DevTester
.\\target\\release\\rustxcraft.exe launch --repo-root . --offline-name DevTester --server 127.0.0.1:25565

# Or import a .starling / .zip / .hmod archive directly
.\\target\\release\\rustxcraft.exe import .\\my-shader-or-modpack.starling`
  },
  msa: {
    title: "Step 6 — Microsoft Device-Code Auth & Online Multiplayer",
    code: `# Store encrypted tokens chunked inside Windows Credential Manager
$env:RUSTXCRAFT_MSA_CLIENT_ID = "<your-azure-app-client-id>"
.\\target\\release\\rustxcraft.exe account sign-in
.\\target\\release\\rustxcraft.exe account list

# Uses single-use --session-file handoff for online-mode servers
.\\target\\release\\rustxcraft.exe launch --repo-root . --server play.example.net:25565`
  }
};

function renderPreset(key) {
  const preset = PRESETS[key] || PRESETS.balanced;
  const grid = document.getElementById("preset-grid");
  if (!grid) return;
  grid.innerHTML = preset.metrics
    .map(
      ([label, val]) =>
        `<div class="metric-box"><div class="metric-label">${label}</div><div class="metric-val">${val}</div></div>`
    )
    .join("");
}

function renderScript(key) {
  const item = QUICKSTART_SCRIPTS[key] || QUICKSTART_SCRIPTS.build;
  const titleEl = document.getElementById("code-title");
  const blockEl = document.getElementById("code-block");
  if (titleEl) titleEl.textContent = item.title;
  if (blockEl) blockEl.textContent = item.code;
}

document.addEventListener("DOMContentLoaded", () => {
  const presetTabs = document.querySelectorAll("[data-preset]");
  presetTabs.forEach((btn) => {
    btn.addEventListener("click", () => {
      presetTabs.forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      renderPreset(btn.dataset.preset);
    });
  });
  renderPreset("balanced");

  const scriptTabs = document.querySelectorAll("[data-script]");
  scriptTabs.forEach((btn) => {
    btn.addEventListener("click", () => {
      scriptTabs.forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      renderScript(btn.dataset.script);
    });
  });
  renderScript("prereq");

  const copyBtn = document.getElementById("copy-code-btn");
  if (copyBtn) {
    copyBtn.addEventListener("click", async () => {
      const code = document.getElementById("code-block")?.textContent || "";
      try {
        await navigator.clipboard.writeText(code);
        copyBtn.textContent = "Copied!";
      } catch {
        copyBtn.textContent = "Select & Copy";
      }
      setTimeout(() => {
        copyBtn.textContent = "Copy PowerShell";
      }, 1600);
    });
  }

  // Showcase Lightbox Modal
  const modal = document.getElementById("lightbox-modal");
  const modalImg = document.getElementById("lightbox-img");
  const modalCaption = document.getElementById("lightbox-caption");
  const closeModal = () => modal?.classList.remove("open");

  document.querySelectorAll(".showcase-media").forEach((el) => {
    el.addEventListener("click", () => {
      const img = el.querySelector("img");
      if (!img || !modal || !modalImg || !modalCaption) return;
      modalImg.src = img.src;
      modalImg.alt = img.alt;
      modalCaption.textContent = img.alt;
      modal.classList.add("open");
    });
  });

  document.getElementById("lightbox-close")?.addEventListener("click", closeModal);
  modal?.addEventListener("click", (ev) => {
    if (ev.target === modal) closeModal();
  });
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape") closeModal();
  });
});
