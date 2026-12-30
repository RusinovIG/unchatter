import js from "@eslint/js";
import ts from "typescript-eslint";
import svelte from "eslint-plugin-svelte";

export default [
  { ignores: ["dist/**", "src-tauri/**", "coverage/**"] },
  js.configs.recommended,
  ...ts.configs.recommended,
  ...svelte.configs.recommended,
  ...svelte.configs.prettier,
  {
    files: ["**/*.svelte"],
    languageOptions: {
      globals: { setInterval: "readonly", clearInterval: "readonly" },
      parserOptions: { parser: ts.parser },
    },
  },
];
