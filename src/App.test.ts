import { cleanup, render, fireEvent, screen, waitFor } from "@testing-library/svelte";
import { afterEach, expect, test, vi } from "vitest";
import App from "./App.svelte";
import { invoke, isTauri } from "@tauri-apps/api/core";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(), isTauri: vi.fn() }));
afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});
const click = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

test("preview supports searching and editing a key without native access", async () => {
  render(App);
  await click("List");
  await fireEvent.input(screen.getByRole("searchbox"), { target: { value: "forward" } });
  await click("Forward delete");
  await click("Add key");
  await screen.findByText("Forward delete · 40 ms", { selector: ".chips button" });
  await click("Keyboard");
  await fireEvent.input(screen.getByRole("slider"), { target: { value: "65" } });
  await click("Update");
  await screen.findByText("Forward delete · 65 ms");
  await click("Remove");
  await waitFor(() => expect(screen.queryByText("Forward delete · 65 ms")).toBeNull());
  expect(invoke).not.toHaveBeenCalled();
});

test("desktop keeps existing rules and shows save failures", async () => {
  vi.mocked(isTauri).mockReturnValue(true);
  vi.mocked(invoke).mockImplementation(async (command) => {
    if (command === "get_settings") return { delays: { 49: 50 } };
    if (command === "status")
      return { allowed: false, blocked: 3, label: "Accessibility required", paused: false };
    if (command === "save_settings") throw new Error("Write failed");
    return false;
  });
  render(App);
  await screen.findByText("Open Accessibility settings");
  await waitFor(() =>
    expect(screen.getByRole("button", { name: "E" }).hasAttribute("disabled")).toBe(false),
  );
  await click("E");
  await click("Add key");
  await screen.findByRole("alert");
  expect(invoke).toHaveBeenCalledWith("save_settings", {
    settings: { delays: { 49: 50, 14: 40 } },
  });
  expect(screen.queryByText("E · 40 ms")).toBeNull();
  expect(screen.getByText("Space · 50 ms")).toBeTruthy();
});
