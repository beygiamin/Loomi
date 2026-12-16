import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createMemoryRouter, RouterProvider } from "react-router-dom";
import { ThemeContext } from "@/app/providers/theme-context";
import "@/i18n";
import { Header } from "./Header";

function renderHeader(initialPath = "/") {
     const setTheme = vi.fn();
     const router = createMemoryRouter([
          { path: "*", element: <Header /> },
     ], {
          initialEntries: [initialPath],
     });

     render(
          <ThemeContext.Provider value={{ theme: "system", setTheme }}>
               <RouterProvider router={router} />
          </ThemeContext.Provider>,
     );
}

describe("Header", () => {
     afterEach(cleanup);

     it("renders a banner landmark containing the Loomi brand", () => {
          renderHeader();

          const banner = screen.getByRole("banner");
          expect(banner).toBeTruthy();
          expect(screen.getByRole("img", { name: "Loomi" })).toBeTruthy();
     });

     it("renders the application navigation inside the header", () => {
          renderHeader("/movies");

          const banner = screen.getByRole("banner");
          expect(
               banner.querySelector('[aria-label="Main navigation"]'),
          ).not.toBeNull();
          expect(
               screen
                    .getByRole("link", { name: "Movies" })
                    .getAttribute("aria-current"),
          ).toBe("page");
     });
});
