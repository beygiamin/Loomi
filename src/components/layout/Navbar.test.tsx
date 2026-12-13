import {
     cleanup,
     render,
     screen,
     waitFor,
     within,
} from "@testing-library/react";
import { afterEach, describe, expect, expectTypeOf, it } from "vitest";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { ThemeContext } from "@/app/providers/theme-context";
import type { NavigationItem } from "@/types/navigation";
import { Navbar } from "./Navbar";
import { changeAppLanguage } from "@/i18n";
import "@/i18n";

describe("Navbar", () => {
     afterEach(async () => {
          cleanup();
          await changeAppLanguage("en");
     });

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

     it("opens the navigation drawer from the left in English LTR", async () => {
          await changeAppLanguage("en");
          const user = userEvent.setup();

          render(
               <ThemeContext.Provider
                    value={{ theme: "system", setTheme: () => undefined }}
               >
                    <MemoryRouter>
                         <Navbar />
                    </MemoryRouter>
               </ThemeContext.Provider>,
          );

          expect(document.documentElement.dir).toBe("ltr");
          expect(screen.getAllByRole("button")[0]).toBe(
               screen.getByRole("button", { name: "Open navigation" }),
          );
          expect(
               screen.getByRole("button", { name: "Open navigation" })
                    .parentElement?.getAttribute("data-side"),
          ).toBe("left");
          await user.click(
               screen.getByRole("button", { name: "Open navigation" }),
          );

          const dialog = await screen.findByRole("dialog", {
               name: "Main navigation",
          });

          expect(dialog.getAttribute("data-side")).toBe("left");
          const brand = within(dialog).getByRole("img", { name: "Loomi" });

          expect(brand.querySelector("img")).not.toBeNull();
          expect(brand.textContent).toBe("");
     });

     it("opens a right-side navigation drawer for Persian and animates closed after navigation", async () => {
          await changeAppLanguage("fa");
          const user = userEvent.setup();

          render(
               <ThemeContext.Provider
                    value={{ theme: "system", setTheme: () => undefined }}
               >
                    <MemoryRouter>
                         <Navbar />
                    </MemoryRouter>
               </ThemeContext.Provider>,
          );

          expect(document.documentElement.dir).toBe("rtl");
          expect(screen.getAllByRole("button")[0]).toBe(
               screen.getByRole("button", { name: "باز کردن پیمایش" }),
          );
          expect(
               screen.getByRole("button", { name: "باز کردن پیمایش" })
                    .parentElement?.getAttribute("data-side"),
          ).toBe("right");
          await user.click(
               screen.getByRole("button", { name: "باز کردن پیمایش" }),
          );

          const dialog = await screen.findByRole("dialog", {
               name: "پیمایش اصلی",
          });
          expect(dialog.getAttribute("data-side")).toBe("right");
          const navigation = within(dialog).getByRole("navigation", {
               name: "پیمایش اصلی",
          });
          const drawer = navigation.closest(
               '[data-slot="mobile-navigation-drawer"]',
          );

          expect(drawer?.className).not.toContain("start-0");
          await user.click(within(navigation).getByRole("link", { name: "فیلم‌ها" }));

          expect(
               screen.getByRole("dialog", { name: "پیمایش اصلی" }),
          ).toBeTruthy();
          await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
     });
});
