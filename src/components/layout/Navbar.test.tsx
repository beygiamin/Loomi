import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createMemoryRouter, RouterProvider } from "react-router-dom";
import { ThemeContext } from "@/app/providers/theme-context";
import "@/i18n";
import { Navbar } from "./Navbar";

function renderNavbar(initialPath = "/") {
     const setTheme = vi.fn();
     const router = createMemoryRouter([
          { path: "*", element: <Navbar /> },
     ], {
          initialEntries: [initialPath],
     });

     render(
          <ThemeContext.Provider value={{ theme: "system", setTheme }}>
               <RouterProvider router={router} />
          </ThemeContext.Provider>,
     );

     return { setTheme };
}

describe("Navbar", () => {
     afterEach(cleanup);

     it("renders labeled navigation links to every main destination", () => {
          renderNavbar();

          expect(screen.getByRole("navigation", { name: "Main navigation" })).toBeTruthy();

          const destinations = [
               ["Home", "/"],
               ["Movies", "/movies"],
               ["TV Shows", "/tv-shows"],
               ["Search", "/search"],
               ["Settings", "/settings"],
          ] as const;

          for (const [name, href] of destinations) {
               expect(
                    screen.getByRole("link", { name }).getAttribute("href"),
               ).toBe(href);
          }
     });

     it("marks only the matching nested route as current", () => {
          renderNavbar("/movies/123");

          expect(
               screen
                    .getByRole("link", { name: "Movies" })
                    .getAttribute("aria-current"),
          ).toBe("page");
          expect(
               screen
                    .getByRole("link", { name: "Home" })
                    .getAttribute("aria-current"),
          ).toBeNull();
     });

     it("renders the theme switcher control", () => {
          renderNavbar();

          expect(
               screen.getByRole("button", { name: "Toggle theme" }),
          ).toBeTruthy();
     });
});
