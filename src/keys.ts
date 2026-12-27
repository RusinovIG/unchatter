// macOS virtual key codes are physical positions. Labels use the US layout.
const labels = [
  "A", "S", "D", "F", "H", "G", "Z", "X", "C", "V", "§ (ISO)", "B", "Q", "W", "E", "R",
  "Y", "T", "1", "2", "3", "4", "6", "5", "=", "9", "7", "-", "8", "0", "]", "O",
  "U", "[", "I", "P", "Return", "L", "J", "'", "K", ";", "\\", ",", "/", "N", "M", ".",
  "Tab", "Space", "`", "Delete",
];

export const names: Record<number, string> = {
  ...Object.fromEntries(labels.map((label, code) => [code, label])),
  53: "Escape", 117: "Forward delete", 123: "Left", 124: "Right", 125: "Down", 126: "Up",
};
export const keys = Object.keys(names).map(Number).sort((a,b) => names[a].localeCompare(names[b], "en"));
