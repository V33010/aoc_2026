import re
import sys
from pathlib import Path

STAR = "⭐"
STAR_DISPLAY = {
    0: "",
    1: STAR,
    2: f"{STAR}<br>{STAR}",
}
MAX_DAYS = 12
USAGE = (
    "Usage: uv run update_score.py d<xx> <0|1|2>  (e.g., uv run update_score.py d07 2)"
)


def main() -> None:
    if (
        len(sys.argv) != 3
        or not re.fullmatch(r"d\d{2}", sys.argv[1])
        or sys.argv[2] not in {"0", "1", "2"}
    ):
        sys.exit(USAGE)

    day = sys.argv[1]
    day_num = int(day[1:])
    if not 1 <= day_num <= MAX_DAYS:
        sys.exit(f"Invalid day '{day}': expected d01 through d{MAX_DAYS:02d}.")

    stars = int(sys.argv[2])
    readme_path = Path(__file__).parent / "README.md"
    if not readme_path.exists():
        sys.exit(f"Could not find {readme_path}.")

    lines = readme_path.read_text(encoding="utf-8").splitlines(keepends=True)

    header_idx = next(
        (i for i, line in enumerate(lines) if line.lstrip().startswith("| Day |")),
        None,
    )
    stars_idx = next(
        (i for i, line in enumerate(lines) if line.lstrip().startswith("| Stars |")),
        None,
    )
    total_idx = next(
        (
            i
            for i, line in enumerate(lines)
            if line.lstrip().startswith("**Total Stars:**")
        ),
        None,
    )

    if header_idx is None or stars_idx is None or total_idx is None:
        sys.exit("Could not find the Progress table or Total Stars line in README.md.")

    day_label = f"{day_num:02d}"
    header_cells = [c.strip() for c in lines[header_idx].strip().strip("|").split("|")]
    stars_cells = [c.strip() for c in lines[stars_idx].strip().strip("|").split("|")]

    if day_label not in header_cells:
        sys.exit(f"Day {day_label} column not found in README.md.")

    col_idx = header_cells.index(day_label)
    while len(stars_cells) < len(header_cells):
        stars_cells.append("")

    stars_cells[col_idx] = STAR_DISPLAY[stars]

    total_stars = sum(cell.count(STAR) for cell in stars_cells[1:])
    max_stars = (len(header_cells) - 1) * 2

    formatted_cells = [stars_cells[0]] + [
        cell if cell else "" for cell in stars_cells[1:]
    ]
    lines[stars_idx] = "| " + " | ".join(formatted_cells) + " |\n"
    lines[total_idx] = f"**Total Stars:** {total_stars} / {max_stars} {STAR}\n"

    readme_path.write_text("".join(lines), encoding="utf-8")

    star_summary = f" ({STAR * stars})" if stars > 0 else ""
    print(
        f"Updated {day} to {stars} star{'s' if stars != 1 else ''}{star_summary}. Total stars: {total_stars} / {max_stars}."
    )


if __name__ == "__main__":
    main()
