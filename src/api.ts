import { invoke } from '@tauri-apps/api/core';
import type { GeneratedFiles, SettingProfile, SelectedMonth } from './types';

export function getCurrentSetting(): Promise<SettingProfile> {
  return invoke('get_current_setting');
}

export function generateReport(
  profile: SettingProfile,
  selectedMonth: SelectedMonth,
  zipName: string,
  freeTextValues: Record<string, string>
): Promise<GeneratedFiles> {
  return invoke('generate_report', { profile, selectedMonth, zipName, freeTextValues });
}

export function finalizeReport(
  paths: string[],
  previewPaths: string[],
  outputFolder: string,
  zipName: string,
  zipPass: string
): Promise<string> {
  return invoke('finalize_report', { paths, previewPaths, outputFolder, zipName, zipPass });
}

export function cancelReport(paths: string[], previewPaths: string[]): Promise<void> {
  return invoke('cancel_report', { paths, previewPaths });
}

export function getAllSettings(): Promise<SettingProfile[]> {
  return invoke('get_all_settings');
}

export function registSetting(): Promise<SettingProfile> {
  return invoke('regist_setting');
}

export function copySetting(id: string): Promise<SettingProfile> {
  return invoke('copy_setting', { id });
}

export function updateSetting(profile: SettingProfile): Promise<void> {
  return invoke('update_setting', { profile });
}

export function switchSetting(id: string): Promise<void> {
  return invoke('switch_setting', { id });
}

export function deleteSetting(id: string): Promise<void> {
  return invoke('delete_setting', { id });
}
