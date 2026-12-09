import { Play } from "lucide-react";
import { Link } from "react-router-dom";
import { Button } from "@/components/ui/button/Button";
import {
     Card,
     CardDescription,
     CardFooter,
     CardHeader,
     CardTitle,
} from "@/components/ui/card";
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
          <li className="min-w-0">
               <Card className="min-w-0 gap-4 rounded-lg border border-border bg-transparent py-4 shadow-none ring-0">
                    <CardHeader className="min-w-0 gap-2 px-4">
                         <CardTitle className="min-w-0 text-sm font-medium">
                              {titleContent}
                         </CardTitle>
                         <CardDescription className="break-all" dir="ltr">
                              {file.path}
                         </CardDescription>
                         <span className="text-sm text-muted-foreground">
                              {availabilityLabel}
                         </span>
                    </CardHeader>
                    <CardFooter className="border-0 bg-transparent p-0 px-4">
                         <Button
                              className="self-start"
                              disabled={isDisabled}
                              onClick={onOpen}
                              type="button"
                         >
                              <Play data-icon="inline-start" />
                              {isOpening ? openingLabel : openLabel}
                         </Button>
                    </CardFooter>
               </Card>
          </li>
     );
}
