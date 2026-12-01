export type EditRuleDetail =
  | { type: 'MonthStart' }
  | { type: 'MonthEnd' }
  | { type: 'DayOfMonth'; day: number }
  | { type: 'FixedText'; text: string }
  | { type: 'FreeText' };

export interface EditRule {
  id: string;
  itemName: string;
  sheetName: string;
  cell: string;
  detail: EditRuleDetail;
}

export interface Template {
  id: string;
  templatePath: string;
  editRules: EditRule[];
  previewEnabled: boolean;
}

export interface SettingProfile {
  id: string;
  name: string;
  templates: Template[];
  outputFolder: string;
  zipFileNameTemplate: string;
  zipPasswordTemplate: string;
  createdAt: string;
  updatedAt: string;
}

export type SelectedMonth =
  | { type: 'previous' }
  | { type: 'current' }
  | { type: 'next' }
  | { type: 'custom'; year: number; month: number };

export interface GeneratedFiles {
  paths: string[];
  previewPaths: string[];
}

export interface FrontendError {
  id: string;
  name: string;
  message: string;
}

export function isFrontendError(e: unknown): e is FrontendError {
  return (
    typeof e === 'object' &&
    e !== null &&
    'id' in e &&
    'name' in e &&
    'message' in e
  );
}
