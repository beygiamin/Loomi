import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";

vi.mock("@/app/providers/AppProviders", () => ({
     AppProviders: () => {
          throw new Error("Provider rendering failed");
     },
}));

describe("App", () => {
     afterEach(() => {
          cleanup();
          vi.restoreAllMocks();
     });

     it("shows the global recovery screen when a provider throws while rendering", () => {
          const consoleError = vi
               .spyOn(console, "error")
               .mockImplementation(() => undefined);

          render(<App />);

          expect(
               screen.getByRole("heading", { name: "Something went wrong." }),
          ).toBeTruthy();
          expect(consoleError).toHaveBeenCalledWith(
               "Application rendering error:",
               expect.objectContaining({
                    message: "Provider rendering failed",
               }),
               expect.any(Object),
          );
     });
});
