# Contributing to DNS Speed Tester

Thank you for your interest in contributing! Here's how you can help.

## Development Setup

1. Install Rust: https://rustup.rs/
2. Clone the repository:
```bash
git clone https://github.com/yourusername/dns-speed-tester.git
cd dns-speed-tester
```
3. Build and run:
```bash
cargo run
```

## Project Structure

```
dns-speed-tester/
├── src/
│   ├── main.rs          # Application entry point
│   ├── ui.rs            # GUI implementation (egui)
│   └── dns_tester.rs    # DNS testing logic
├── Cargo.toml           # Dependencies and build config
└── README.md
```

## Making Changes

1. Create a new branch:
```bash
git checkout -b feature/your-feature-name
```

2. Make your changes and test:
```bash
cargo test
cargo run
```

3. Format your code:
```bash
cargo fmt
```

4. Check for issues:
```bash
cargo clippy
```

5. Commit and push:
```bash
git add .
git commit -m "Description of your changes"
git push origin feature/your-feature-name
```

6. Open a Pull Request on GitHub

## Ideas for Contributions

- Add more DNS providers
- Improve UI/UX
- Add export functionality (CSV, JSON)
- Add custom DNS server testing
- Improve error handling
- Add unit tests
- Optimize performance
- Add localization support

## Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Write clear commit messages
- Add comments for complex logic
- Keep functions focused and small

## Questions?

Open an issue or discussion on GitHub!
