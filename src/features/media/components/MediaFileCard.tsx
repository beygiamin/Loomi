import { Play } from "lucide-react";
import { Link } from "react-router-dom";
import { Button } from "@/components/ui/button/Button";
import type { MediaFile } from "../types";

type MediaFileCardProps = {
     file: MediaFile;
     title?: string;
     to?: string;
     availabilityLabel: string;
     openLabel: string;
     openingLabel: string;
     isOpening: boolean;
     isDisabled: boolean;
     onOpen: () => void;
};

export function MediaFileCard({
     file,
     title = file.filename,
     to,
     availabilityLabel,
     openLabel,
     openingLabel,
     isOpening,
     isDisabled,
     onOpen,
}: MediaFileCardProps) {
     const titleContent = to ? (
          <Link className="truncate font-medium hover:text-primary" to={to}>
               {title}
          </Link>
     ) : (
          <span className="font-medium">{title}</span>
     );

     return (
          <li className="flex min-w-0 flex-col gap-4 rounded-lg border border-border p-4">
               <div className="flex min-w-0 flex-col gap-2">
                    {titleContent}
                    <span
                         className="break-all text-sm text-muted-foreground"
                         dir="ltr"
                    >
                         {file.path}
                    </span>
                    <span className="text-sm text-muted-foreground">
                         {availabilityLabel}
                    </span>
               </div>
               <Button
                    className="self-start"
                    disabled={isDisabled}
                    onClick={onOpen}
                    type="button"
               >
                    <Play data-icon="inline-start" />
                    {isOpening ? openingLabel : openLabel}
               </Button>
          </li>
     );
}
