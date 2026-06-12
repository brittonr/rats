let HexColor = String
let SemanticColors = {
  primary | HexColor,
  secondary | HexColor,
  background | HexColor,
  surface | HexColor,
  text | HexColor,
  text_muted | HexColor,
  success | HexColor,
  warning | HexColor,
  error | HexColor,
}
let ThemePreset = {
  name | String,
  variant | String,
  colors | SemanticColors,
  spacing | { compact | Number, normal | Number, relaxed | Number },
  borders | { radius | Number, width | Number },
  emphasis | { focused | String, disabled | String, selected | String },
  renderers | { ratatui | Array String, meteorite | Array String },
}
in
{
  contract = ThemePreset,
  presets = [
    {
      name = "rats-terminal-dark",
      variant = "dark",
      colors = {
        primary = "#5ea1ff",
        secondary = "#66d9ef",
        background = "#101216",
        surface = "#1b1f27",
        text = "#f4f4f5",
        text_muted = "#9ca3af",
        success = "#22c55e",
        warning = "#facc15",
        error = "#ef4444",
      },
      spacing = { compact = 1, normal = 2, relaxed = 3 },
      borders = { radius = 1, width = 1 },
      emphasis = { focused = "bold", disabled = "dim", selected = "reverse" },
      renderers = {
        ratatui = ["Color::Rgb", "Modifier"],
        meteorite = ["css-custom-properties"],
      },
    },
    {
      name = "rats-light",
      variant = "light",
      colors = {
        primary = "#2563eb",
        secondary = "#0891b2",
        background = "#ffffff",
        surface = "#f8fafc",
        text = "#111827",
        text_muted = "#6b7280",
        success = "#16a34a",
        warning = "#d97706",
        error = "#dc2626",
      },
      spacing = { compact = 1, normal = 2, relaxed = 4 },
      borders = { radius = 2, width = 1 },
      emphasis = { focused = "bold", disabled = "dim", selected = "reverse" },
      renderers = {
        ratatui = ["Color::Rgb", "Modifier"],
        meteorite = ["css-custom-properties"],
      },
    },
  ],
}
