import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { MemoryRouter } from "react-router-dom";
import { ThemeContext } from "@/app/providers/theme-context";
import { Header } from "./Header";
import "@/i18n";

describe("Header", () => {
     afterEach(cleanup);

     it("uses a hamburger on mobile and a link bar on desktop", () => {
          const { container } = render(
               <ThemeContext.Provider
                    value={{ theme: "system", setTheme: () => undefined }}
               >
                    <MemoryRouter>
                         <Header />
                    </MemoryRouter>
               </ThemeContext.Provider>,
          );

          const headerRow = container.querySelector("header > div");
          const navigation = container.querySelector("nav");
          const menuButton = screen.getByRole("button", {
               name: "Open navigation",
          });

          expect(headerRow?.className).not.toMatch(
               /\b(?:justify-between|lg:grid)\b/,
          );
          expect(navigation?.className).not.toMatch(/\b(?:hidden|lg:flex)\b/);
          expect(menuButton.className).not.toContain("lg:hidden");
     });

     it("renders the Loomi wordmark with the application icon", () => {
          render(
               <ThemeContext.Provider
                    value={{ theme: "system", setTheme: () => undefined }}
               >
                    <MemoryRouter>
                         <Header />
                    </MemoryRouter>
               </ThemeContext.Provider>,
          );

          const brand = screen.getByRole("img", { name: "Loomi" });

          expect(brand.textContent).toBe("Loomi");
          expect(brand.querySelector("img")?.getAttribute("src")).toBe(
               "/loomi.svg",
          );
     });
});
