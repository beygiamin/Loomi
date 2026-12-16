import { useEffect, useState } from "react";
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
import type { LibraryRoot, MediaType } from "@/features/media/types";
import { changeAppLanguage, type Locale } from "@/i18n";
import typographyStyles from "@/styles/typography.module.css";

const MEDIA_TYPES: MediaType[] = ["movie", "tv_show"];

export default function Settings() {
     const { t, i18n } = useTranslation();
     const {
          addLibraryRoot,
          isScanning,
          listLibraryRoots,
          removeLibraryRoot,
          retryLibraryStorage,
          scanError,
          scanLibrary,
          scanSummary,
     } = useMediaLibrary();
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

     /** Loads the saved roots for both supported media types.
      * @returns Whether the root lists were loaded successfully.
      */
     async function loadRoots(): Promise<boolean> {
          setStorageError(null);
          setIsLoadingRoots(true);

          try {
               const [movieRoots, tvShowRoots] = await Promise.all(
                    MEDIA_TYPES.map(mediaType =>
                         listLibraryRoots(mediaType),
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

     /** Opens a folder picker and registers, reloads, and scans a selection.
      * @param mediaType - Kind of media that the selected folder will contain.
      * @returns A promise that settles after selection processing completes.
      */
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
                    await addLibraryRoot(selection, mediaType);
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

     /** Removes a saved media root and reloads the configured root lists.
      * @param path - Path of the root to remove.
      * @param mediaType - Media kind associated with the root.
      * @returns A promise that settles after removal and reload complete.
      */
     async function removeFolder(path: string, mediaType: MediaType) {
          setFolderOperationError(null);
          setIsUpdatingRoots(true);

          try {
               await removeLibraryRoot(path, mediaType);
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

     /** Retries database initialization and reloads roots and their media scans.
      * @returns A promise that settles after recovery and any scans complete.
      */
     async function retryStorageInitialization() {
          setStorageError(null);
          setIsUpdatingRoots(true);

          try {
               await retryLibraryStorage();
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

     /** Changes the active interface language and persists the selection.
      * @param nextLocale - Locale to activate and save.
      * @returns A promise that settles after the language change attempt.
      */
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
               <h1 className={typographyStyles.pageTitle}>{t("settings.title")}</h1>
               <div className={styles.content}>
                    <div className={styles.settingsCard}>
                         <div className={styles.field}>
                              <label
                                   className={typographyStyles.fieldLabel}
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
                                        className={`${typographyStyles.error} ${styles.spacedError}`}
                                        id="language-error"
                                        role="alert"
                                   >
                                        {languageError}
                                   </p>
                              )}
                         </div>
                         <div className={styles.field}>
                              <span className={typographyStyles.fieldLabel}>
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
                                             className={styles.mediaType}
                                             key={mediaType}
                                        >
                                             <h2 className={styles.mediaTypeTitle}>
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
                                                       className={`${typographyStyles.error} ${styles.spacedError}`}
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
                                                            className={styles.scanSummary}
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
                                                            <ul className={styles.scanErrors}>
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
                                        className={`${typographyStyles.error} ${styles.spacedError}`}
                                        role="alert"
                                   >
                                        {folderPickerError}
                                   </p>
                              )}
                              {folderOperationError && (
                                   <p
                                        aria-live="assertive"
                                        className={`${typographyStyles.error} ${styles.spacedError}`}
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
                                        <AlertDescription className={styles.storageErrorDescription}>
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
