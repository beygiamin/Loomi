import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button/Button";
import { Alert, AlertDescription } from "@/components/ui/alert";
import styles from "./Settings.module.css";
import {
     Select,
     SelectContent,
     SelectGroup,
     SelectItem,
     SelectTrigger,
     SelectValue,
} from "@/components/ui/Select";
import { useMediaLibrary } from "@/features/media/MediaLibraryProvider";
import type { MediaType } from "@/features/media/types";
import { changeAppLanguage, type Locale } from "@/i18n";

type LibraryRoot = {
     id: number;
     path: string;
     mediaType: MediaType;
};

const MEDIA_TYPES: MediaType[] = ["movie", "tv_show"];

export default function Settings() {
     const { t, i18n } = useTranslation();
     const { isScanning, scanError, scanLibrary, scanSummary } =
          useMediaLibrary();
     const [roots, setRoots] = useState<Record<MediaType, LibraryRoot[]>>({
          movie: [],
          tv_show: [],
     });
     const [isLoadingRoots, setIsLoadingRoots] = useState(true);
     const [isUpdatingRoots, setIsUpdatingRoots] = useState(false);
     const [storageError, setStorageError] = useState<string | null>(null);
     const [folderOperationError, setFolderOperationError] = useState<
          string | null
     >(null);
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
               const [movieRoots, tvShowRoots] = await Promise.all(
                    MEDIA_TYPES.map(mediaType =>
                         invoke<LibraryRoot[]>("list_library_roots", {
                              mediaType,
                         }),
                    ),
               );
               setRoots({ movie: movieRoots, tv_show: tvShowRoots });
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

     async function selectFolder(mediaType: MediaType) {
          setFolderPickerError(null);
          setFolderOperationError(null);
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
                         mediaType,
                    });
                    await loadRoots();
                    await scanLibrary(mediaType);
               } catch (error) {
                    console.error("Unable to save selected media folder:", error);
                    setFolderOperationError(
                         `${t("settings.mediaFolder.operationError")} ${String(error)}`,
                    );
               } finally {
                    setIsUpdatingRoots(false);
               }
          }
     }

     async function removeFolder(path: string, mediaType: MediaType) {
          setFolderOperationError(null);
          setIsUpdatingRoots(true);

          try {
               await invoke("remove_library_root", { path, mediaType });
               await loadRoots();
          } catch (error) {
               console.error("Unable to remove saved media folder:", error);
               setFolderOperationError(
                   `${t("settings.mediaFolder.operationError")} ${String(error)}`,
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
               if (await loadRoots()) {
                    await Promise.all(
                         MEDIA_TYPES.map(mediaType => scanLibrary(mediaType)),
                    );
               }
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
                                        <SelectGroup>
                                             {languages.map(language => (
                                                  <SelectItem
                                                       key={language.value}
                                                       value={language.value}
                                                  >
                                                       {language.label}
                                                  </SelectItem>
                                             ))}
                                        </SelectGroup>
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
                              <span className="type-field-label">
                                   {t("settings.mediaFolder.label")}
                              </span>
                              {MEDIA_TYPES.map(mediaType => {
                                   const typeRoots = roots[mediaType];
                                   const summary = scanSummary[mediaType];
                                   const label = t(
                                        mediaType === "movie"
                                             ? "navigation.movies"
                                             : "navigation.tvShows",
                                   );
                                   const selectLabel = t(
                                        mediaType === "movie"
                                             ? "settings.mediaFolder.selectMovies"
                                             : "settings.mediaFolder.selectTvShows",
                                   );

                                   return (
                                        <div
                                             className="flex flex-col gap-3"
                                             key={mediaType}
                                        >
                                             <h2 className="text-sm font-semibold">
                                                  {label}
                                             </h2>
                                             <div className={styles.folderControls}>
                                                  <Button
                                                       className={styles.folderButton}
                                                       disabled={
                                                            isLoadingRoots ||
                                                            isUpdatingRoots ||
                                                            isScanning[mediaType] ||
                                                            Boolean(storageError)
                                                       }
                                                       onClick={() =>
                                                            void selectFolder(mediaType)
                                                       }
                                                       type="button"
                                                       variant="outline"
                                                  >
                                                       <FolderOpen data-icon="inline-start" />
                                                       {selectLabel}
                                                  </Button>
                                             </div>
                                             {scanError[mediaType] && (
                                                  <p
                                                       aria-live="assertive"
                                                       className="mt-2 type-error"
                                                       role="alert"
                                                  >
                                                       {t(
                                                            "settings.mediaFolder.scanError",
                                                       )}{" "}
                                                       {scanError[mediaType]}
                                                  </p>
                                             )}
                                             {summary && summary.errorCount > 0 && (
                                                       <div
                                                            aria-live="polite"
                                                            className="mt-2 text-sm text-muted-foreground"
                                                            role="status"
                                                       >
                                                            <p>
                                                                 {t(
                                                                      "settings.mediaFolder.scanPartialError",
                                                                      {
                                                                           count: summary.errorCount,
                                                                      },
                                                                 )}
                                                            </p>
                                                            <ul className="mt-1 flex flex-col gap-1">
                                                                 {summary.errors.map(error => (
                                                                           <li
                                                                                dir="ltr"
                                                                                key={error}
                                                                           >
                                                                                {error}
                                                                           </li>
                                                                      ))}
                                                            </ul>
                                                       </div>
                                                  )}
                                             {isLoadingRoots ? (
                                                  <p
                                                       aria-live="polite"
                                                       role="status"
                                                  >
                                                       {t(
                                                            "settings.mediaFolder.loading",
                                                       )}
                                                  </p>
                                             ) : storageError ? null : typeRoots.length ===
                                               0 ? (
                                                  <p>
                                                       {t(
                                                            "settings.mediaFolder.empty",
                                                       )}
                                                  </p>
                                             ) : (
                                                  <ul
                                                       aria-label={t(
                                                            "settings.mediaFolder.selectedRoots",
                                                            { mediaType: label },
                                                       )}
                                                       className={styles.rootList}
                                                  >
                                                       {typeRoots.map(root => (
                                                                 <li
                                                                      className={styles.rootItem}
                                                                      key={root.id}
                                                                 >
                                                                      <span
                                                                           dir="ltr"
                                                                      >
                                                                           {root.path}
                                                                      </span>
                                                                      <Button
                                                                           aria-label={t(
                                                                                "settings.mediaFolder.remove",
                                                                                {
                                                                                     path: root.path,
                                                                                },
                                                                           )}
                                                                           disabled={
                                                                                isUpdatingRoots ||
                                                                                isScanning[
                                                                                     mediaType
                                                                                ] ||
                                                                                Boolean(
                                                                                     storageError,
                                                                                )
                                                                           }
                                                                           onClick={() =>
                                                                                void removeFolder(
                                                                                     root.path,
                                                                                     mediaType,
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
                                   );
                              })}
                              {folderPickerError && (
                                   <p
                                        aria-live="polite"
                                        className="mt-2 type-error"
                                        role="alert"
                                   >
                                        {folderPickerError}
                                   </p>
                              )}
                              {folderOperationError && (
                                   <p
                                        aria-live="assertive"
                                        className="mt-2 type-error"
                                        role="alert"
                                   >
                                        {folderOperationError}
                                   </p>
                              )}
                              {storageError && (
                                   <Alert
                                        variant="destructive"
                                        className={styles.storageError}
                                   >
                                        <AlertDescription className="text-destructive">
                                             {storageError}
                                        </AlertDescription>
                                        <Button
                                             disabled={isUpdatingRoots}
                                             onClick={retryStorageInitialization}
                                             type="button"
                                             variant="outline"
                                        >
                                             {t("settings.mediaFolder.retry")}
                                        </Button>
                                   </Alert>
                              )}
                         </div>
                    </div>
               </div>
          </section>
     );
}
