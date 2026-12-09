import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { MemoryRouter } from "react-router-dom";
import { ThemeContext } from "@/app/providers/theme-context";
import { Header } from "./Header";
import "@/i18n";

describe("Header", () => {
     afterEach(cleanup);

     it("uses a stacked compact layout before the desktop breakpoint", () => {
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
          const navigation = screen.getByRole("navigation", {
               name: "Main navigation",
          });

          expect(headerRow?.className).toContain("flex-col");
          expect(headerRow?.className).toContain("sm:grid");
          expect(navigation.className).toContain("min-w-0");
          expect(navigation.querySelector("ul")?.className).toContain(
               "grid-cols-5",
          );
     });
});
