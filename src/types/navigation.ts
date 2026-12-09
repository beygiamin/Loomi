import type { resources } from "@/i18n/resources";

type NavigationLabel = `navigation.${keyof typeof resources.en.translation.navigation}`;

export type NavigationItem = {
     to: string;
     label: NavigationLabel;
};
