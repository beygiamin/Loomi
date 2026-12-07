import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button/Button";
import styles from "./Settings.module.css";
import {
     Select,
     SelectContent,
     SelectItem,
     SelectTrigger,
     SelectValue,
} from "@/components/ui/Select";
import { useLibrary } from "@/features/movies/LibraryProvider";
import { changeAppLanguage, type Locale } from "@/i18n";

type LibraryRoot = {
     id: number;
     path: string;
};

export default function Settings() {
     const { t, i18n } = useTranslation();
     const { isScanning, scanError, scanLibrary, scanSummary } = useLibrary();
     const [roots, setRoots] = useState<LibraryRoot[]>([]);
     const [isLoadingRoots, setIsLoadingRoots] = useState(true);
     const [isUpdatingRoots, setIsUpdatingRoots] = useState(false);
     const [storageError, setStorageError] = useState<string | null>(null);
     const [folderPickerError, setFolderPickerError] = useState<string | null>(
          null,
     );
     const [languageError, setLanguageError] = useState<string | null>(null);
     const locale: Locale = i18n.resolvedLanguage === "fa" ? "fa" : "en";
     const languages = [
          { value: "en", label: t("settings.language.english") },
          { value: "fa", label: t("settings.language.persian") },
     ] satisfies { value: Locale; label: string }[];

     useEffect(() => {
          void loadRoots();
     }, []);

     async function loadRoots(): Promise<boolean> {
          setStorageError(null);
          setIsLoadingRoots(true);

          try {
               setRoots(await invoke<LibraryRoot[]>("list_library_roots"));
               return true;
          } catch (error) {
               console.error("Unable to load saved media folders:", error);
               setStorageError(
                    `${t("settings.mediaFolder.storageError")} ${String(error)}`,
               );
               return false;
          } finally {
               setIsLoadingRoots(false);
          }
     }

     async function selectFolder() {
          setFolderPickerError(null);
          let selection: string | string[] | null;

          try {
               selection = await open({
                    directory: true,
                    multiple: false,
               });
          } catch (error) {
               console.error("Unable to select a media folder:", error);
               setFolderPickerError(t("settings.mediaFolder.error"));
               return;
          }

          if (typeof selection === "string") {
               setIsUpdatingRoots(true);

               try {
                    await invoke<LibraryRoot>("add_library_root", {
                         path: selection,
                    });
                    await loadRoots();
                    await scanLibrary();
               } catch (error) {
                    console.error("Unable to save selected media folder:", error);
                    setStorageError(
                         `${t("settings.mediaFolder.storageError")} ${String(error)}`,
                    );
               } finally {
                    setIsUpdatingRoots(false);
               }
          }
     }

     async function removeFolder(path: string) {
          setStorageError(null);
          setIsUpdatingRoots(true);

          try {
               await invoke("remove_library_root", { path });
               await loadRoots();
          } catch (error) {
               console.error("Unable to remove saved media folder:", error);
               setStorageError(
                    `${t("settings.mediaFolder.storageError")} ${String(error)}`,
               );
          } finally {
               setIsUpdatingRoots(false);
          }
     }

     async function retryStorageInitialization() {
          setStorageError(null);
          setIsUpdatingRoots(true);

          try {
               await invoke("retry_library_storage");
               await loadRoots();
               await scanLibrary();
          } catch (error) {
               console.error("Unable to initialize local library storage:", error);
               setStorageError(
                    `${t("settings.mediaFolder.storageError")} ${String(error)}`,
               );
          } finally {
               setIsUpdatingRoots(false);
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
          <section>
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
                              >
                                   {t("settings.mediaFolder.label")}
                              </label>
                              <div className={styles.folderControls}>
                                   <Button
                                        className={styles.folderButton}
                                        disabled={
                                             isLoadingRoots ||
                                             isUpdatingRoots ||
                                             isScanning ||
                                             Boolean(storageError)
                                        }
                                        onClick={selectFolder}
                                        type="button"
                                        variant="outline"
                                   >
                                        <FolderOpen data-icon="inline-start" />
                                        {t("settings.mediaFolder.select")}
                                   </Button>
                              </div>
                              {folderPickerError && (
                                   <p
                                        aria-live="polite"
                                        className="mt-2 type-error"
                                        role="alert"
                                   >
                                       {folderPickerError}
                                   </p>
                              )}
                              {storageError && (
                                   <div
                                        aria-live="assertive"
                                        className={styles.storageError}
                                        role="alert"
                                   >
                                        <p>{storageError}</p>
                                        <Button
                                             disabled={isUpdatingRoots}
                                             onClick={retryStorageInitialization}
                                             type="button"
                                             variant="outline"
                                        >
                                             {t("settings.mediaFolder.retry")}
                                        </Button>
                                   </div>
                              )}
                              {scanError && (
                                   <p
                                        aria-live="assertive"
                                        className="mt-2 type-error"
                                        role="alert"
                                   >
                                        {t("settings.mediaFolder.scanError")}{" "}
                                        {scanError}
                                   </p>
                              )}
                              {scanSummary && scanSummary.errorCount > 0 && (
                                   <div
                                        aria-live="polite"
                                        className="mt-2 text-sm text-muted-foreground"
                                        role="status"
                                   >
                                        <p>
                                             {t(
                                                  "settings.mediaFolder.scanPartialError",
                                                  {
                                                       count: scanSummary.errorCount,
                                                  },
                                             )}
                                        </p>
                                        <ul className="mt-1 flex flex-col gap-1">
                                             {scanSummary.errors.map(error => (
                                                  <li dir="ltr" key={error}>
                                                       {error}
                                                  </li>
                                             ))}
                                        </ul>
                                   </div>
                              )}
                              {isLoadingRoots ? (
                                   <p aria-live="polite" role="status">
                                        {t("settings.mediaFolder.loading")}
                                   </p>
                              ) : storageError ? null : roots.length === 0 ? (
                                   <p>{t("settings.mediaFolder.empty")}</p>
                              ) : (
                                   <ul
                                        aria-label={t(
                                             "settings.mediaFolder.selectedRoots",
                                        )}
                                        className={styles.rootList}
                                   >
                                        {roots.map(root => (
                                             <li
                                                  className={styles.rootItem}
                                                  key={root.id}
                                             >
                                                  <span dir="ltr">{root.path}</span>
                                                  <Button
                                                       aria-label={t(
                                                            "settings.mediaFolder.remove",
                                                            { path: root.path },
                                                       )}
                                                        disabled={
                                                             isUpdatingRoots ||
                                                             isScanning ||
                                                             Boolean(storageError)
                                                        }
                                                       onClick={() =>
                                                            void removeFolder(
                                                                 root.path,
                                                            )
                                                       }
                                                       size="icon-sm"
                                                       type="button"
                                                       variant="ghost"
                                                  >
                                                       <Trash2 aria-hidden="true" />
                                                  </Button>
                                             </li>
                                        ))}
                                   </ul>
                              )}
                         </div>
                    </div>
               </div>
          </section>
     );
}
