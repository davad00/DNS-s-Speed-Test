# 🌐 DNS Speed Tester

A fast, beautiful, and cross-platform DNS speed testing tool built with Rust and egui.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-stable-orange.svg)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-lightgrey.svg)

## ✨ Features

- 🚀 **Fast & Efficient**: Built with Rust for maximum performance
- 🎨 **Beautiful GUI**: Modern, intuitive interface using egui
- 📊 **Comprehensive Testing**: Tests 10 popular DNS providers across 5 domains
- 📈 **Detailed Results**: Shows average, min, max response times and success rates
- 🏆 **Ranked Results**: Automatically sorts providers by speed
- 💻 **Cross-Platform**: Works on Windows, Linux, and macOS

## 📥 Download

Download the latest release for your platform:

- [Windows (x64)](https://github.com/yourusername/dns-speed-tester/releases/latest/download/dns-speed-tester-windows-x64.exe)
- [Linux (x64)](https://github.com/yourusername/dns-speed-tester/releases/latest/download/dns-speed-tester-linux-x64)
- [macOS (x64)](https://github.com/yourusername/dns-speed-tester/releases/latest/download/dns-speed-tester-macos-x64)

## 🎯 Tested DNS Providers

- Cloudflare (1.1.1.1)
- Google (8.8.8.8)
- Quad9 (9.9.9.9)
- OpenDNS (208.67.222.222)
- Comodo (8.26.56.26)
- AdGuard (94.140.14.14)
- CleanBrowsing (185.228.168.9)
- Alternate DNS (76.76.19.19)
- DNS.WATCH (84.200.69.80)
- Yandex DNS (77.88.8.8)

## 🛠️ Building from Source

### Prerequisites

- [Rust](https://rustup.rs/) (stable toolchain)

### Build Steps

```bash
# Clone the repository
git clone https://github.com/yourusername/dns-speed-tester.git
cd dns-speed-tester

# Build the project
cargo build --release

# Run the application
cargo run --release
```

The compiled executable will be in `target/release/dns-speed-tester` (or `.exe` on Windows).

## 🚀 Usage

1. Launch the application
2. Click the "▶ Start Test" button
3. Wait for the tests to complete (usually 10-30 seconds)
4. View the ranked results with detailed statistics
5. Click "🔄 Test Again" to run another test

## 📊 Understanding Results

- **Average Time**: Mean response time across all test domains
- **Min Time**: Fastest response time recorded
- **Max Time**: Slowest response time recorded
- **Success Rate**: Percentage of successful DNS queries

Lower times indicate faster DNS resolution. The fastest provider is highlighted with a 🥇 medal.

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built with [egui](https://github.com/emilk/egui) - an easy-to-use immediate mode GUI library
- DNS resolution powered by [trust-dns](https://github.com/bluejekyll/trust-dns)
- Inspired by the need for a fast, cross-platform DNS testing tool

## 📧 Contact

Your Name - [@yourtwitter](https://twitter.com/yourtwitter)

Project Link: [https://github.com/yourusername/dns-speed-tester](https://github.com/yourusername/dns-speed-tester)

---

⭐ If you find this tool useful, please consider giving it a star on GitHub!
