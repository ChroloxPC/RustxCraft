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
  build: {
    title: "Windows 11 x64 MSVC Release Build",
    code: `$env:RUSTFLAGS = "-Zthreads=8 -C target-feature=+crt-static"

# 1. CLI + Resource Preparer + Rust Game Client
cargo build --release -p rustxcraft-cli -p rustxcraft-prepare
cargo build --release -p rustxcraft-game

# 2. Native GPUI Desktop Launcher
cargo build --release --manifest-path launcher/Cargo.toml --bin rustxcraft-launcher`
  },
  bootstrap: {
    title: "Official Mojang Bootstrap & Java 25 Auto-Cleanup",
    code: `# Download official Mojang 26.3 client, server, libraries & assets
# Export schema-v7 rustxcraft-data.bin resources, then clean temporary JDK 25
.\\target\\release\\rustxcraft.exe bootstrap --repo-root . --cleanup-java

# Verify prepared resource integrity & inspect environment diagnostics
.\\target\\release\\rustxcraft.exe check --repo-root .
.\\target\\release\\rustxcraft.exe diagnostics`
  },
  offline: {
    title: "Offline Profile (Single-Player, LAN & online-mode=false)",
    code: `# Create an explicit offline profile and connect cleanly without spoofing MSA auth
.\\target\\release\\rustxcraft.exe account add-offline DevTester
.\\target\\release\\rustxcraft.exe launch --repo-root . --offline-name DevTester --server 127.0.0.1:25565

# Or import a .starling / .zip / .hmod archive directly
.\\target\\release\\rustxcraft.exe import .\\my-shader-or-modpack.starling`
  },
  msa: {
    title: "Microsoft Device-Code Auth & Online Multiplayer",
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
  renderScript("build");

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
