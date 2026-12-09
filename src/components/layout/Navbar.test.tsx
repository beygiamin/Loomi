import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, expectTypeOf, it } from "vitest";
import { MemoryRouter } from "react-router-dom";
import { ThemeContext } from "@/app/providers/theme-context";
import type { NavigationItem } from "@/types/navigation";
import { Navbar } from "./Navbar";
import "@/i18n";

describe("Navbar", () => {
     afterEach(cleanup);

     it("exposes a reusable navigation item type", () => {
          expectTypeOf<NavigationItem>().toMatchTypeOf<{
               to: string;
               label: string;
          }>();
     });

     it("groups its route links in a navigation list", () => {
          render(
               <ThemeContext.Provider
                    value={{ theme: "system", setTheme: () => undefined }}
               >
                    <MemoryRouter>
                         <Navbar />
                    </MemoryRouter>
               </ThemeContext.Provider>,
          );

          const navigation = screen.getByRole("navigation", {
               name: "Main navigation",
          });
          const list = within(navigation).getByRole("list");

          expect(within(list).getAllByRole("link")).toHaveLength(5);
          expect(
               within(list)
                    .getAllByRole("link")
                    .map(link => link.getAttribute("href")),
          ).toEqual(["/", "/movies", "/tv-shows", "/search", "/settings"]);
     });
});
