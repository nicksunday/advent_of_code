# Advent of Code scaffolding
# Usage:
#   just new 2026 01 rust
#   just new 2026 01 go
#   just new 2026 01 python

default_lang := "rust"
templates := "templates"

# Create a new day with optional language (rust, go, or python)
new year day lang=default_lang:
    #!/usr/bin/env bash
    set -euo pipefail
    
    dir="{{year}}/day{{day}}"
    
    if [[ -d "$dir" ]]; then
        echo "Directory $dir already exists!"
        exit 1
    fi
    
    mkdir -p "$dir"
    touch "$dir/input.txt"
    touch "$dir/example.input.txt"
    
    case "{{lang}}" in
        rust|rs)
            # Initialize a shared Cargo.toml for the year if it doesn't exist yet
            if [[ ! -f "{{year}}/Cargo.toml" ]]; then
                cat <<EOF > "{{year}}/Cargo.toml"
[package]
name = "aoc-{{year}}"
version = "0.1.0"
edition = "2024"
EOF
            fi

            # Register this day as a binary in the year's Cargo.toml
            cat <<EOF >> "{{year}}/Cargo.toml"

[[bin]]
name = "day{{day}}"
path = "day{{day}}/main.rs"
EOF
            cp "{{templates}}/main.rs" "$dir/main.rs"
            echo "Created $dir with Rust boilerplate"
            ;;
        go)
            cp "{{templates}}/main.go" "$dir/main.go"
            echo "Created $dir with Go boilerplate"
            ;;
        python|py)
            cp "{{templates}}/solution.py" "$dir/solution.py"
            echo "Created $dir with Python boilerplate"
            ;;
        *)
            echo "Unknown language: {{lang}}. Use 'rust', 'go', or 'python'."
            exit 1
            ;;
    esac

# Run solution
# just run 2026 01           -> uses input.txt
# just run 2026 01 example   -> uses example.input.txt
# just run 2026 01 example1  -> uses example1.input.txt
run year day input="":
    #!/usr/bin/env bash
    set -euo pipefail
    dir="{{year}}/day{{day}}"
    
    if [[ -f "$dir/main.rs" ]]; then
        cd "{{year}}"
        cargo run --release --bin "day{{day}}" -- {{input}}
    elif [[ -f "$dir/main.go" ]]; then
        cd "$dir"
        go run main.go {{input}}
    elif [[ -f "$dir/solution.py" ]]; then
        cd "$dir"
        python solution.py {{input}}
    else
        echo "No main.rs, main.go, or solution.py found in $dir"
        exit 1
    fi

