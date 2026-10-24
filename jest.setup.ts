import "@testing-library/jest-dom";
import { afterEach, beforeEach, jest } from "@jest/globals";

beforeEach(() => {
  globalThis.fetch = jest.fn() as unknown as typeof fetch;

  jest.spyOn(console, "error").mockImplementation(() => {});
  jest.spyOn(console, "warn").mockImplementation(() => {});
  jest.spyOn(console, "log").mockImplementation(() => {});
});

afterEach(() => {
  (globalThis.fetch as jest.Mock).mockReset();
});
