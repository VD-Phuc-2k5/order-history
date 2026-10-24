import type { Config } from "jest";

const config: Config = {
  rootDir: ".",
  preset: "ts-jest",
  testEnvironment: "jsdom",

  setupFilesAfterEnv: ["<rootDir>/jest.setup.ts"],

  moduleNameMapper: {
    "^@/(.*)$": "<rootDir>/src/$1",
    "^.+\\.module\\.(css|sass|scss)$": "identity-obj-proxy",
    "^.+\\.(css|sass|scss)$": "identity-obj-proxy",
  },

  coveragePathIgnorePatterns: ["/node_modules/", "/.next/", "/src-tauri/", "/contexts/"],

  transformIgnorePatterns: ["/node_modules/", "\\.pnp\\.[^\\/]+$"],

  clearMocks: true,
  restoreMocks: true,
};

export default config;
