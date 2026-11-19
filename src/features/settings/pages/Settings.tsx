import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button/Button";
import { Input } from "@/components/ui/Input";
import styles from "./Settings.module.css";
import {
     Select,
     SelectContent,
     SelectItem,
     SelectTrigger,
     SelectValue,
} from "@/components/ui/Select";
import { changeAppLanguage, type Locale } from "@/i18n";

export default function Settings() {
     const { t, i18n } = useTranslation();
     const [folderPath, setFolderPath] = useState("");
     const [error, setError] = useState<string | null>(null);
     const [languageError, setLanguageError] = useState<string | null>(null);
     const locale: Locale = i18n.resolvedLanguage === "fa" ? "fa" : "en";
     const languages = [
          { value: "en", label: t("settings.language.english") },
          { value: "fa", label: t("settings.language.persian") },
     ] satisfies { value: Locale; label: string }[];

     async function selectFolder() {
          setError(null);

          try {
               const selection = await open({
                    directory: true,
                    multiple: false,
               });

               if (typeof selection === "string") {
                    setFolderPath(selection);
               }
          } catch (error) {
               console.error("Unable to select folder:", error);
               setError(t("settings.mediaFolder.error"));
          }
     }

     async function selectLanguage(nextLocale: Locale) {
          setLanguageError(null);

          try {
               await changeAppLanguage(nextLocale);
          } catch (error) {
               console.error("Unable to save the language preference:", error);
               setLanguageError(t("settings.language.changeError"));
          }
     }

     return (
          <section className="layout-container layout-page">
               <h1 className="type-page-title">{t("settings.title")}</h1>
               <div className={styles.content}>
                    <div className={styles.settingsCard}>
                         <div className={styles.field}>
                              <label
                                   className="type-field-label"
                                   htmlFor="language"
                              >
                                   {t("settings.language.label")}
                              </label>
                              <Select
                                   items={languages}
                                   onValueChange={value => {
                                        if (value === "en" || value === "fa") {
                                             void selectLanguage(value);
                                        }
                                   }}
                                   value={locale}
                              >
                                   <SelectTrigger
                                        aria-describedby={
                                             languageError
                                                  ? "language-error"
                                                  : undefined
                                        }
                                        aria-invalid={Boolean(languageError)}
                                        className={styles.languageSelect}
                                        id="language"
                                   >
                                        <SelectValue />
                                   </SelectTrigger>
                                   <SelectContent align="start">
                                        {languages.map(language => (
                                             <SelectItem
                                                  key={language.value}
                                                  value={language.value}
                                             >
                                                  {language.label}
                                             </SelectItem>
                                        ))}
                                   </SelectContent>
                              </Select>
                              {languageError && (
                                   <p
                                        aria-live="polite"
                                        className="mt-2 type-error"
                                        id="language-error"
                                        role="alert"
                                   >
                                        {languageError}
                                   </p>
                              )}
                         </div>
                         <div className={styles.field}>
                              <label
                                   className="type-field-label"
                                   htmlFor="media-folder"
                              >
                                   {t("settings.mediaFolder.label")}
                              </label>
                              <div className={styles.folderControls}>
                                   <Input
                                        className={styles.folderInput}
                                        dir={folderPath ? "ltr" : undefined}
                                        id="media-folder"
                                        placeholder={t(
                                             "settings.mediaFolder.empty",
                                        )}
                                        readOnly
                                        value={folderPath}
                                   />
                                   <Button
                                        className={styles.folderButton}
                                        onClick={selectFolder}
                                        type="button"
                                        variant="outline"
                                   >
                                        <FolderOpen data-icon="inline-start" />
                                        {t("settings.mediaFolder.select")}
                                   </Button>
                              </div>
                              {error && (
                                   <p
                                        aria-live="polite"
                                        className="mt-2 type-error"
                                        role="alert"
                                   >
                                        {error}
                                   </p>
                              )}
                         </div>
                    </div>
               </div>
          </section>
     );
}
