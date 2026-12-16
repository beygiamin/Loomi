import { Button as ButtonPrimitive } from "@base-ui/react/button";
import { cva, type VariantProps } from "class-variance-authority";

import styles from "./Button.module.css";
import { cn } from "@/lib/utils";

export const buttonVariants = cva(
     styles.button,
     {
          variants: {
               variant: {
                    default: styles.default,
                    outline: styles.outline,
                    secondary: styles.secondary,
                    ghost: styles.ghost,
                    destructive: styles.destructive,
                    link: styles.link,
               },
               size: {
                    default: styles.sizeDefault,
                    xs: styles.sizeXs,
                    sm: styles.sizeSm,
                    lg: styles.sizeLg,
                    icon: styles.sizeIcon,
                    "icon-xs": styles.sizeIconXs,
                    "icon-sm": styles.sizeIconSm,
                    "icon-lg": styles.sizeIconLg,
               },
          },
          defaultVariants: {
               variant: "default",
               size: "default",
          },
     },
);

type ButtonProps = ButtonPrimitive.Props & VariantProps<typeof buttonVariants>;

export function Button({
     className,
     variant = "default",
     size = "default",
     ...props
}: ButtonProps) {
     return (
          <ButtonPrimitive
               data-slot="button"
               className={cn(buttonVariants({ variant, size, className }))}
               {...props}
          />
     );
}
