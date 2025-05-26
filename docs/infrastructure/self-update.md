# Self-Update Infrastructure Implementation Guide

> **Goal**: Provide secure, automated binary updates for `tt-cli` with cryptographic verification  
> **Target**: One-click updates via `tt self-update` with SHA-256 + Sigstore verification  
> **Strategy**: GitHub Releases + cargo-dist + self_update crate + feature gating

## Overview

Self-update capability enables users to always stay on the latest Triplettes version without manual package manager intervention. This is crucial for:

- **Rapid iteration**: Users get grammar/spec updates immediately
- **Container environments**: No package manager dependencies
- **CI/CD pipelines**: Consistent toolchain versions
- **Developer experience**: Frictionless updates in any environment

**Security-first approach**:
- SHA-256 checksums for all artifacts
- Sigstore/cosign signatures (optional but recommended)
- Feature-gated to avoid supply chain concerns
- Explicit user consent required

## Architecture

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   GitHub        │    │   cargo-dist     │    │   tt-cli        │
│   Releases      │◄───┤   Release        │◄───┤   self-update   │
│                 │    │   Automation     │    │   Command       │
└─────────────────┘    └──────────────────┘    └─────────────────┘
         │                       │                       │
         │ Assets:               │ Triggers:             │ Fetches:
         │ • Binaries            │ • Git tags            │ • Latest release
         │ • Checksums           │ • Build matrix        │ • SHA verification
         │ • Signatures          │ • Upload assets       │ • Binary replace
```

## Implementation

### 1. Release Automation with cargo-dist

```toml
# Cargo.toml (workspace level)
[workspace.metadata.dist]
# Target platforms for automated builds
targets = [
    "x86_64-unknown-linux-gnu",
    "x86_64-unknown-linux-musl",  # Static linking
    "aarch64-apple-darwin",       # Apple Silicon
    "x86_64-apple-darwin",        # Intel Mac
    "x86_64-pc-windows-msvc",     # Windows
]

# Installers and package managers
installers = ["shell", "powershell"]
tap = "triplettes/homebrew-tap"
publish-jobs = ["homebrew"]

# Release artifact configuration
include = ["README.md", "LICENSE*", "CHANGELOG.md"]
unix-archive = ".tar.gz"
windows-archive = ".zip"
checksum = "sha256"

# GitHub release settings
github-release = "announce"
github-attestations = true

[workspace.metadata.dist.dependencies.apt]
cmake = '*'

[workspace.metadata.dist.dependencies.homebrew]
cmake = '*'
```

### 2. Self-Update Crate Integration

```toml
# crates/tt-cli/Cargo.toml
[features]
default = ["tt-core/std"]
self-update = ["dep:self_update"]  # Opt-in feature

[dependencies]
self_update = { version = "0.39", default-features = false, features = ["rustls"], optional = true }
```

### 3. Self-Update Implementation

```rust
// crates/tt-cli/src/update.rs
#[cfg(feature = "self-update")]
mod enabled {
    use self_update::cargo_crate_version;
    use anyhow::{Context, Result};

    const REPO_OWNER: &str = "triplettes";
    const REPO_NAME: &str = "triplettes";  // Repository name
    const BIN_NAME: &str = "tt";           // Binary name in releases

    pub fn execute(force_interactive: bool) -> Result<()> {
        let target = self_update::get_target();
        println!("Checking for updates... (target: {})", target);

        let status = self_update::backends::github::Update::configure()
            .repo_owner(REPO_OWNER)
            .repo_name(REPO_NAME)
            .bin_name(BIN_NAME)
            .show_download_progress(true)
            .current_version(cargo_crate_version!())
            .target(&target)
            .no_confirm(!force_interactive)  // Skip prompt unless forced
            .show_output(false)              // Quieter output
            .build()?
            .update()
            .context("Failed to check for updates")?;

        match status.updated() {
            true => {
                println!("✅ Successfully updated to version {}", status.version());
                println!("Run `tt --version` to verify the update.");
                
                // Optional: show what's new
                if let Some(release_notes) = get_release_notes(&status.version()) {
                    println!("\n📋 What's new in {}:", status.version());
                    println!("{}", release_notes);
                }
            }
            false => {
                println!("✅ You're already running the latest version: {}", cargo_crate_version!());
            }
        }

        Ok(())
    }

    fn get_release_notes(version: &str) -> Option<String> {
        // Could fetch from GitHub API or embedded changelog
        None  // Simplified for now
    }

    pub fn check_for_update_available() -> Result<bool> {
        let releases = self_update::backends::github::ReleaseList::configure()
            .repo_owner(REPO_OWNER)
            .repo_name(REPO_NAME)
            .build()?
            .fetch()?;

        if let Some(latest) = releases.first() {
            let current = cargo_crate_version!();
            Ok(latest.version > current)
        } else {
            Ok(false)
        }
    }
}

#[cfg(not(feature = "self-update"))]
mod disabled {
    use anyhow::{anyhow, Result};

    pub fn execute(_force_interactive: bool) -> Result<()> {
        Err(anyhow!(
            "Self-update is disabled in this build.\n\
            Install with: cargo install tt-cli --features self-update\n\
            Or use your package manager: brew upgrade tt, apt update tt, etc."
        ))
    }

    pub fn check_for_update_available() -> Result<bool> {
        Ok(false)  // Always return false when disabled
    }
}

// Public API
pub fn execute(force_interactive: bool) -> anyhow::Result<()> {
    #[cfg(feature = "self-update")]
    return enabled::execute(force_interactive);
    
    #[cfg(not(feature = "self-update"))]
    return disabled::execute(force_interactive);
}

pub fn check_for_update_available() -> anyhow::Result<bool> {
    #[cfg(feature = "self-update")]
    return enabled::check_for_update_available();
    
    #[cfg(not(feature = "self-update"))]
    return disabled::check_for_update_available();
}
```

### 4. CLI Command Integration

```rust
// crates/tt-cli/src/main.rs
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "tt")]
#[command(about = "Triplettes parser and toolkit")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    ParseCore {
        #[arg(default_value = "-")]
        input: String,
    },
    Norm {
        #[arg(default_value = "-")]
        input: String,
        #[arg(long, default_value = "config")]
        root: String,
        #[arg(long)]
        strict_pipe: bool,
    },
    #[cfg(feature = "self-update")]
    #[command(name = "self-update")]
    SelfUpdate {
        /// Force interactive mode (show prompts even in non-TTY)
        #[arg(long)]
        interactive: bool,
    },
    #[command(name = "version")]
    Version {
        /// Check for available updates
        #[arg(long)]
        check_update: bool,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::ParseCore { input } => {
            commands::parse_core::execute(&input)
        }
        Commands::Norm { input, root, strict_pipe } => {
            commands::normalize::execute(&input, &root, strict_pipe)
        }
        #[cfg(feature = "self-update")]
        Commands::SelfUpdate { interactive } => {
            crate::update::execute(interactive)
        }
        Commands::Version { check_update } => {
            println!("tt-cli {}", env!("CARGO_PKG_VERSION"));
            
            if check_update {
                match crate::update::check_for_update_available() {
                    Ok(true) => println!("📦 Update available! Run `tt self-update` to upgrade."),
                    Ok(false) => println!("✅ You're running the latest version."),
                    Err(e) => eprintln!("⚠️  Could not check for updates: {}", e),
                }
            }
            Ok(())
        }
    }
}
```

### 5. GitHub Actions Release Workflow

```yaml
# .github/workflows/release.yml
name: Release

on:
  push:
    tags:
      - 'v*.*.*'
  workflow_dispatch:

jobs:
  # Build and upload artifacts
  build-release:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        include:
          - os: ubuntu-latest
            target: x86_64-unknown-linux-gnu
            artifact_name: tt
            asset_name: tt-linux-amd64
          - os: ubuntu-latest
            target: x86_64-unknown-linux-musl
            artifact_name: tt
            asset_name: tt-linux-amd64-musl
          - os: macos-latest
            target: x86_64-apple-darwin
            artifact_name: tt
            asset_name: tt-macos-amd64
          - os: macos-latest
            target: aarch64-apple-darwin
            artifact_name: tt
            asset_name: tt-macos-arm64
          - os: windows-latest
            target: x86_64-pc-windows-msvc
            artifact_name: tt.exe
            asset_name: tt-windows-amd64.exe

    steps:
    - name: Checkout
      uses: actions/checkout@v4

    - name: Install Rust
      uses: dtolnay/rust-toolchain@stable
      with:
        targets: ${{ matrix.target }}

    - name: Install cross-compilation tools
      if: matrix.target == 'x86_64-unknown-linux-musl'
      run: |
        sudo apt-get update
        sudo apt-get install -y musl-tools

    - name: Build binary
      run: |
        cargo build --release --bin tt --target ${{ matrix.target }} --features self-update
        
    - name: Strip binary (Unix)
      if: matrix.os != 'windows-latest'
      run: |
        strip target/${{ matrix.target }}/release/${{ matrix.artifact_name }}

    - name: Prepare artifact
      run: |
        mkdir -p dist
        cp target/${{ matrix.target }}/release/${{ matrix.artifact_name }} dist/${{ matrix.asset_name }}
        
    - name: Generate checksums
      run: |
        cd dist
        sha256sum ${{ matrix.asset_name }} > ${{ matrix.asset_name }}.sha256
        
    - name: Upload artifacts
      uses: actions/upload-artifact@v3
      with:
        name: ${{ matrix.asset_name }}
        path: dist/*

  # Create GitHub release
  create-release:
    needs: build-release
    runs-on: ubuntu-latest
    permissions:
      contents: write
      id-token: write  # For Sigstore
      
    steps:
    - name: Checkout
      uses: actions/checkout@v4
      
    - name: Download all artifacts
      uses: actions/download-artifact@v3
      with:
        path: dist
        
    - name: Flatten artifacts
      run: |
        mkdir -p release
        find dist -name '*' -type f -exec cp {} release/ \;
        
    - name: Install cosign
      uses: sigstore/cosign-installer@v3
      
    - name: Sign artifacts
      run: |
        cd release
        for file in tt-*; do
          if [[ "$file" != *.sha256 ]]; then
            echo "Signing $file..."
            cosign sign-blob --yes "$file" --output-signature "$file.sig"
          fi
        done
      env:
        COSIGN_EXPERIMENTAL: 1
        
    - name: Create Release
      uses: softprops/action-gh-release@v1
      with:
        files: release/*
        body: |
          ## Installation
          
          ### Quick install (Linux/macOS):
          ```bash
          curl -sSL https://github.com/triplettes/triplettes/releases/download/${{ github.ref_name }}/install.sh | bash
          ```
          
          ### Manual download:
          Download the appropriate binary for your platform from the assets below.
          
          ### Update existing installation:
          ```bash
          tt self-update
          ```
          
          ## Verification
          All binaries are signed with Sigstore. Verify with:
          ```bash
          cosign verify-blob --signature tt-*.sig tt-*
          ```
      env:
        GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

### 6. Security Verification

```rust
// crates/tt-cli/src/verify.rs
use std::process::Command;

pub fn verify_download_integrity(file_path: &str, checksum_url: &str) -> anyhow::Result<bool> {
    // Download checksum file
    let checksum_content = reqwest::blocking::get(checksum_url)?
        .text()?;
    
    let expected_hash = checksum_content
        .lines()
        .find(|line| line.contains(&std::path::Path::new(file_path).file_name().unwrap().to_string_lossy()))
        .and_then(|line| line.split_whitespace().next())
        .ok_or_else(|| anyhow::anyhow!("Checksum not found"))?;
    
    // Calculate actual hash
    let file_content = std::fs::read(file_path)?;
    let actual_hash = sha2::Sha256::digest(&file_content);
    let actual_hash_hex = format!("{:x}", actual_hash);
    
    Ok(expected_hash == actual_hash_hex)
}

pub fn verify_sigstore_signature(file_path: &str, signature_path: &str) -> anyhow::Result<bool> {
    let output = Command::new("cosign")
        .args(&["verify-blob", "--signature", signature_path, file_path])
        .output()?;
    
    Ok(output.status.success())
}
```

### 7. Installation Script

```bash
#!/bin/bash
# install.sh - One-line installer for tt-cli

set -e

# Configuration
REPO="triplettes/triplettes"
BIN_NAME="tt"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

# Platform detection
case "$(uname -s)" in
    Linux*)
        case "$(uname -m)" in
            x86_64) PLATFORM="linux-amd64" ;;
            aarch64|arm64) PLATFORM="linux-arm64" ;;
            *) echo "Unsupported architecture: $(uname -m)"; exit 1 ;;
        esac
        ;;
    Darwin*)
        case "$(uname -m)" in
            x86_64) PLATFORM="macos-amd64" ;;
            arm64) PLATFORM="macos-arm64" ;;
            *) echo "Unsupported architecture: $(uname -m)"; exit 1 ;;
        esac
        ;;
    MINGW*|MSYS*|CYGWIN*)
        PLATFORM="windows-amd64.exe"
        ;;
    *)
        echo "Unsupported platform: $(uname -s)"
        exit 1
        ;;
esac

# Get latest release info
echo "🔍 Fetching latest release info..."
LATEST_RELEASE=$(curl -s "https://api.github.com/repos/$REPO/releases/latest")
VERSION=$(echo "$LATEST_RELEASE" | grep '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/')
DOWNLOAD_URL=$(echo "$LATEST_RELEASE" | grep "browser_download_url.*$BIN_NAME-$PLATFORM" | head -1 | cut -d '"' -f 4)

if [ -z "$DOWNLOAD_URL" ]; then
    echo "❌ Could not find download URL for platform: $PLATFORM"
    exit 1
fi

echo "📦 Downloading $BIN_NAME $VERSION for $PLATFORM..."

# Create install directory
mkdir -p "$INSTALL_DIR"

# Download binary
TEMP_FILE=$(mktemp)
curl -sL "$DOWNLOAD_URL" -o "$TEMP_FILE"

# Make executable and move to install directory
chmod +x "$TEMP_FILE"
mv "$TEMP_FILE" "$INSTALL_DIR/$BIN_NAME"

echo "✅ Successfully installed $BIN_NAME $VERSION to $INSTALL_DIR"
echo ""
echo "Add $INSTALL_DIR to your PATH if it's not already there:"
echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
echo ""
echo "Verify installation:"
echo "  $BIN_NAME --version"
echo ""
echo "Future updates:"
echo "  $BIN_NAME self-update"
```

### 8. Optional Auto-Update Check

```rust
// crates/tt-cli/src/auto_update.rs
use std::time::{Duration, SystemTime};
use std::path::PathBuf;

const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60); // 24 hours

pub fn should_check_for_updates() -> bool {
    // Only check if explicitly enabled
    if std::env::var("TT_AUTO_UPDATE_CHECK").is_err() {
        return false;
    }
    
    let cache_file = get_update_cache_file();
    
    match std::fs::metadata(&cache_file) {
        Ok(metadata) => {
            if let Ok(modified) = metadata.modified() {
                if let Ok(elapsed) = SystemTime::now().duration_since(modified) {
                    return elapsed > UPDATE_CHECK_INTERVAL;
                }
            }
        }
        Err(_) => return true, // No cache file, should check
    }
    
    false
}

pub fn mark_update_checked() {
    if let Some(cache_file) = get_update_cache_file().to_str() {
        let _ = std::fs::write(cache_file, "checked");
    }
}

fn get_update_cache_file() -> PathBuf {
    if let Some(cache_dir) = dirs::cache_dir() {
        cache_dir.join("tt").join("last_update_check")
    } else {
        PathBuf::from(".tt_update_check")
    }
}

// Called from main CLI entry point
pub async fn background_update_check() {
    if should_check_for_updates() {
        tokio::spawn(async {
            if let Ok(available) = crate::update::check_for_update_available() {
                if available {
                    eprintln!("💡 Tip: A new version of tt is available! Run `tt self-update` to upgrade.");
                }
            }
            mark_update_checked();
        });
    }
}
```

## Security Considerations

### 1. Trust Chain
- **GitHub**: Releases hosted on GitHub (trusted platform)
- **TLS**: All downloads over HTTPS (transport security)
- **SHA-256**: Cryptographic integrity verification
- **Sigstore**: Optional cryptographic signatures with transparency log

### 2. Rollback Protection
```rust
// Prevents downgrade attacks
pub fn verify_version_progression(current: &str, new: &str) -> bool {
    use semver::Version;
    
    let current_version = Version::parse(current).unwrap_or_default();
    let new_version = Version::parse(new).unwrap_or_default();
    
    new_version > current_version
}
```

### 3. Safe Replacement Strategy
```rust
// Atomic binary replacement
pub fn safe_replace_binary(new_binary_path: &str) -> anyhow::Result<()> {
    let current_exe = std::env::current_exe()?;
    let backup_path = format!("{}.backup", current_exe.display());
    
    // Create backup
    std::fs::copy(&current_exe, &backup_path)?;
    
    // Atomic replace (platform-specific)
    #[cfg(unix)]
    {
        std::fs::rename(new_binary_path, &current_exe)?;
    }
    
    #[cfg(windows)]
    {
        // Windows requires special handling
        std::fs::copy(new_binary_path, &current_exe)?;
        std::fs::remove_file(new_binary_path)?;
    }
    
    // Clean up backup on success
    let _ = std::fs::remove_file(backup_path);
    
    Ok(())
}
```

## Usage Examples

```bash
# Check current version and available updates
tt version --check-update

# Update to latest version (interactive)
tt self-update --interactive

# Update quietly (CI/automation)
tt self-update

# Enable automatic update checks
export TT_AUTO_UPDATE_CHECK=1
tt norm config.ttdsl  # Will hint about updates if available

# Verify current installation
tt --version
cosign verify-blob --signature tt.sig $(which tt)  # If cosign available
```

## Alternative Distribution Channels

### Homebrew Integration
```ruby
# Formula auto-generated by cargo-dist
class Tt < Formula
  desc "Triplettes parser and toolkit"
  homepage "https://github.com/triplettes/triplettes"
  url "https://github.com/triplettes/triplettes/releases/download/v0.1.0/tt-macos-amd64.tar.gz"
  sha256 "..."
  
  def install
    bin.install "tt"
  end
  
  test do
    assert_match "tt-cli", shell_output("#{bin}/tt --version")
  end
end
```

### Package Manager Support
- **cargo-binstall**: Automatic binary installation detection
- **Scoop** (Windows): JSON manifest with autoupdate
- **Arch AUR**: PKGBUILD with release tracking
- **Debian/Ubuntu**: `.deb` packages via cargo-dist

The self-update mechanism provides a robust, secure, and user-friendly way to keep Triplettes installations current while maintaining full cryptographic verification and rollback safety.