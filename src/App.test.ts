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

test("timed pause shows remaining time and can be cancelled", async () => {
  vi.mocked(isTauri).mockReturnValue(true);
  let minutes = 0;
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "get_settings") return { delays: { 49: 40 } };
    if (command === "set_pause") minutes = (args as { minutes: number }).minutes;
    if (command === "status")
      return {
        allowed: true,
        paused: !!minutes,
        label: minutes ? "Paused" : "Active",
        blocked: 0,
        remaining: minutes * 60,
      };
    return false;
  });
  render(App);
  await screen.findByText("Active");
  const duration = screen.getByLabelText("Pause duration");
  await waitFor(() => expect(duration.hasAttribute("disabled")).toBe(false));
  await fireEvent.change(duration, { target: { value: "5" } });
  await click("Pause");
  await screen.findByText("5:00 left");
  await click("Resume");
  await screen.findByText("Active");
  expect(minutes).toBe(0);
});

test("statistics display the configured key's rate and reset independently", async () => {
  vi.mocked(isTauri).mockReturnValue(true);
  let stats: Record<number, { presses: number; blocked: number }> | null = null;
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "get_settings") return { delays: { 49: 40 } };
    if (command === "collect_stats")
      stats = (args as { enabled: boolean }).enabled
        ? stats
          ? {}
          : { 49: { presses: 8, blocked: 2 } }
        : null;
    if (command === "status")
      return { allowed: true, paused: false, label: "Active", blocked: 10, stats };
    return false;
  });
  render(App);
  await screen.findByText("Active");
  await fireEvent.click(screen.getByText("Key statistics"));
  const toggle = screen.getByLabelText("Track this session");
  await waitFor(() => expect(toggle.hasAttribute("disabled")).toBe(false));
  await fireEvent.click(toggle);
  await screen.findByText("25.0%");
  await click("Reset statistics");
  await screen.findByText("—");
  expect(screen.getByText("10")).toBeTruthy();
  await fireEvent.click(toggle);
  await waitFor(() => expect(screen.queryByRole("table")).toBeNull());
});

test("calibration only measures the selected key and never saves automatically", async () => {
  render(App);
  await click("Calibrate");
  const field = screen.getByLabelText("Calibration test field");
  async function tap(time: number, code = "Space") {
    for (const [type, timeStamp] of [
      ["keydown", time],
      ["keyup", time + 10],
    ] as const) {
      const event = new KeyboardEvent(type, { code, bubbles: true, cancelable: true });
      Object.defineProperty(event, "timeStamp", { value: timeStamp });
      await fireEvent(field, event);
    }
  }
  await tap(1, "KeyE");
  await screen.findByText(/0 \/ 12 single taps/);
  for (let i = 0; i < 12; i++) await tap(i * 1000);
  await tap(11030);
  await click("Test double taps");
  for (let i = 12; i < 17; i++) {
    await tap(i * 1000);
    await tap(i * 1000 + 100);
  }
  await click("Use 25 ms");
  expect((screen.getByRole("slider") as HTMLInputElement).value).toBe("25");
  expect(screen.getByText("Add key")).toBeTruthy();
  expect(invoke).not.toHaveBeenCalled();
});

test("checking for updates waits for approval to install the offered version", async () => {
  vi.mocked(isTauri).mockReturnValue(true);
  const updates = {
    current: "0.1.0",
    enabled: true,
    automatic: true,
    busy: false,
    message: "",
    available: "",
  };
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "get_settings") return { delays: {} };
    if (command === "check_updates") updates.available = "0.2.0";
    if (command === "automatic_updates") updates.automatic = (args as { enabled: boolean }).enabled;
    if (command === "status")
      return { allowed: true, paused: false, label: "Active", blocked: 0, updates: { ...updates } };
    return false;
  });
  render(App);
  const toggle = await screen.findByLabelText(/Check automatically/);
  await waitFor(() => expect(toggle.hasAttribute("disabled")).toBe(false));
  await fireEvent.click(toggle);
  await waitFor(() => expect((toggle as HTMLInputElement).checked).toBe(false));
  await click("Check for updates");
  await screen.findByText("Version 0.2.0 available");
  expect(invoke).not.toHaveBeenCalledWith("install_update", expect.anything());
  await click("Install and restart");
  expect(invoke).toHaveBeenCalledWith("install_update", { version: "0.2.0" });
});
