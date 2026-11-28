/**
 * Built-in backgrounds. They are drawn with CSS gradients, so they are sharp at any size,
 * cost nothing to download and never look pixelated or stretched.
 */

export interface BackgroundPreset {
  id: string;
  name: string;
  dark: string;
  light: string;
}

const blob = (x: number, y: number, color: string, size = 55) => `radial-gradient(circle at ${x}% ${y}%, ${color} 0%, transparent ${size}%)`;

export const backgroundPresets: BackgroundPreset[] = [
  {
    id: "aurora",
    name: "Aurora",
    dark: [blob(12, 18, "#6d3df5cc"), blob(88, 12, "#e5394b99", 45), blob(70, 92, "#1fb6a688", 50), blob(20, 95, "#3b82f677", 45), "linear-gradient(135deg, #0d0918, #140b22 55%, #070b14)"].join(", "),
    light: [blob(10, 15, "#a78bfaaa"), blob(90, 10, "#fda4af99", 45), blob(75, 95, "#5eead499", 50), blob(15, 92, "#93c5fd88", 45), "linear-gradient(135deg, #f6f3ff, #fdf2f8 55%, #ecfeff)"].join(", "),
  },
  {
    id: "nebula",
    name: "Nebula",
    dark: [blob(30, 30, "#8b5cf6bb", 40), blob(70, 65, "#ec4899aa", 42), blob(50, 50, "#1e1b4b", 90), "linear-gradient(160deg, #05030b, #120624)"].join(", "),
    light: [blob(30, 30, "#c4b5fdcc", 42), blob(72, 65, "#f9a8d4bb", 44), "linear-gradient(160deg, #faf5ff, #fdf4ff)"].join(", "),
  },
  {
    id: "dusk",
    name: "Dusk",
    dark: [blob(85, 15, "#f97316aa", 40), blob(15, 85, "#7c3aedcc", 55), blob(50, 40, "#be185d88", 45), "linear-gradient(180deg, #1a0b1f, #0b0712)"].join(", "),
    light: [blob(85, 15, "#fdba74cc", 42), blob(15, 85, "#c4b5fdcc", 55), blob(50, 40, "#fbcfe8aa", 45), "linear-gradient(180deg, #fff7ed, #faf5ff)"].join(", "),
  },
  {
    id: "ocean",
    name: "Ocean",
    dark: [blob(20, 20, "#0ea5e9aa", 50), blob(80, 80, "#2563ebbb", 50), blob(75, 20, "#14b8a688", 40), "linear-gradient(200deg, #04111f, #061a2e)"].join(", "),
    light: [blob(20, 20, "#7dd3fccc", 50), blob(80, 80, "#93c5fdcc", 50), blob(75, 20, "#99f6e4bb", 40), "linear-gradient(200deg, #f0f9ff, #eff6ff)"].join(", "),
  },
  {
    id: "forest",
    name: "Forest",
    dark: [blob(15, 25, "#10b981aa", 45), blob(85, 75, "#65a30d88", 45), blob(55, 10, "#0d948888", 40), "linear-gradient(160deg, #04120c, #0a1410)"].join(", "),
    light: [blob(15, 25, "#6ee7b7cc", 45), blob(85, 75, "#bef264aa", 45), blob(55, 10, "#99f6e4aa", 40), "linear-gradient(160deg, #f0fdf4, #f7fee7)"].join(", "),
  },
  {
    id: "ember",
    name: "Ember",
    dark: [blob(20, 80, "#dc2626bb", 50), blob(80, 20, "#f59e0b99", 45), blob(60, 60, "#7c2d12aa", 50), "linear-gradient(135deg, #140605, #0e0707)"].join(", "),
    light: [blob(20, 80, "#fca5a5cc", 50), blob(80, 20, "#fde68acc", 45), "linear-gradient(135deg, #fff1f2, #fffbeb)"].join(", "),
  },
  {
    id: "sakura",
    name: "Sakura",
    dark: [blob(25, 30, "#f472b6aa", 45), blob(75, 70, "#c084fc99", 45), blob(80, 15, "#fb718566", 35), "linear-gradient(135deg, #160a14, #100a18)"].join(", "),
    light: [blob(25, 30, "#fbcfe8ee", 48), blob(75, 70, "#e9d5ffdd", 48), blob(80, 15, "#fecdd3cc", 35), "linear-gradient(135deg, #fff1f7, #faf5ff)"].join(", "),
  },
  {
    id: "mono",
    name: "Graphite",
    dark: [blob(20, 20, "#ffffff14", 50), blob(80, 85, "#a78bfa1f", 50), "linear-gradient(160deg, #0b0b0e, #121218)"].join(", "),
    light: [blob(20, 20, "#00000010", 50), blob(80, 85, "#7c3aed14", 50), "linear-gradient(160deg, #f8f8fa, #eeeef2)"].join(", "),
  },
];

export function presetCss(id: string | null, theme: "dark" | "light"): string | null {
  const p = backgroundPresets.find((b) => b.id === id);
  return p ? p[theme] : null;
}
