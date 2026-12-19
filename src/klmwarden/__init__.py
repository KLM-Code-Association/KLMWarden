import shlex


def main() -> None:
    print("KLMWarden CLI")
    print("Type 'help' to see commands or 'exit' to quit.")

    while True:
        try:
            raw_command = input("KLMWarden> ").strip()
        except (EOFError, KeyboardInterrupt):
            print()
            break

        if not raw_command:
            continue

        try:
            parts = shlex.split(raw_command)
        except ValueError:
            print("Invalid command syntax.")
            continue

        command = parts[0].lower()
        args = parts[1:]

        if command in {"exit", "quit"}:
            break
        if command in {"help", "--help", "-h"}:
            show_help()
        elif command == "clear":
            print("\033[2J\033[H", end="")
        else:
            print(f"Unknown command: {command}. Type 'help' for available commands.")


def show_help() -> None:
    print("Commands:")
    print("  help       Show this help message")
    print("  clear      Clear the terminal")
    print("  exit       Exit KLMWarden")
