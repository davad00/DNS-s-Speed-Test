# Quick Start Guide

## For Windows Users

### Option 1: Download Pre-built Executable (Easiest)
1. Go to the [Releases page](https://github.com/davad00/DNS-s-Speed-Test/releases)
2. Download `dns-speed-tester-windows-x64.exe`
3. Double-click to run (Windows may show a security warning - click "More info" then "Run anyway")

### Option 2: Build from Source
1. Install Rust from https://rustup.rs/
2. Open Command Prompt or PowerShell
3. Run these commands:
```cmd
git clone https://github.com/davad00/DNS-s-Speed-Test.git
cd DNS-s-Speed-Test
build.bat
```
4. The executable will be in `target\release\dns-speed-tester.exe`

## For Linux Users

### Option 1: Download Pre-built Binary
```bash
wget https://github.com/davad00/DNS-s-Speed-Test/releases/latest/download/dns-speed-tester-linux-x64
chmod +x dns-speed-tester-linux-x64
./dns-speed-tester-linux-x64
```

### Option 2: Build from Source
```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone and build
git clone https://github.com/davad00/DNS-s-Speed-Test.git
cd DNS-s-Speed-Test
cargo build --release
./target/release/dns-speed-tester
```

## For macOS Users

### Option 1: Download Pre-built Binary
```bash
curl -L https://github.com/davad00/DNS-s-Speed-Test/releases/latest/download/dns-speed-tester-macos-x64 -o dns-speed-tester
chmod +x dns-speed-tester
./dns-speed-tester
```

### Option 2: Build from Source
```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone and build
git clone https://github.com/davad00/DNS-s-Speed-Test.git
cd DNS-s-Speed-Test
cargo build --release
./target/release/dns-speed-tester
```

## Using the Application

1. **Launch**: Open the application
2. **Start Test**: Click the "▶ Start Test" button
3. **Wait**: The test takes 30-60 seconds to complete
4. **View Results**: See ranked DNS providers with detailed statistics
5. **Click Results**: Click any provider to see and copy DNS addresses
6. **Retest**: Click "🔄 Test Again" to run another test

## Troubleshooting

### Windows: "Windows protected your PC" warning
- Click "More info"
- Click "Run anyway"
- This is normal for unsigned executables

### Linux: Permission denied
```bash
chmod +x dns-speed-tester-linux-x64
```

### All platforms: Firewall blocking
- The app needs internet access to test DNS servers
- Allow the application through your firewall if prompted

## What Gets Tested?

The application tests these DNS providers with both primary and secondary servers:
- Cloudflare (1.1.1.1 & 1.0.0.1)
- Google (8.8.8.8 & 8.8.4.4)
- Quad9 (9.9.9.9 & 149.112.112.112)
- OpenDNS, Comodo, AdGuard, CleanBrowsing, Alternate DNS, DNS.WATCH, Yandex

Across these domains:
- google.com, facebook.com, youtube.com, amazon.com, wikipedia.org

## Need Help?

- Report issues: https://github.com/davad00/DNS-s-Speed-Test/issues
- Read the full README: [README.md](README.md)
