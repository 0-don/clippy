import { Component, createSignal, onSettled, Show } from "solid-js";
import { errorMessage, invokeCommand } from "../../lib/tauri";
import { InvokeCommand } from "../../types/tauri-invoke";
import { useLanguage } from "../provider/language-provider";

type UpdateInfo = { version: string; installable: boolean };

export const UpdateStatus: Component = () => {
  const { t } = useLanguage();
  const [update, setUpdate] = createSignal<UpdateInfo | null>(null);
  const [installing, setInstalling] = createSignal(false);
  const [error, setError] = createSignal("");

  onSettled(() => {
    void invokeCommand(InvokeCommand.CheckUpdate).then(setUpdate);
  });

  const install = () => {
    setInstalling(true);
    invokeCommand(InvokeCommand.InstallUpdate).catch((e: unknown) => {
      setError(errorMessage(e));
      setInstalling(false);
    });
  };

  return (
    <Show
      when={update()}
      fallback={
        <p class="text-sm">{t("ABOUT.NO_UPDATES_CURRENTLY_AVAILABLE")}</p>
      }
    >
      {(available) => (
        <div class="flex flex-col items-center gap-2">
          <p class="text-sm">
            {t("ABOUT.UPDATE_AVAILABLE", { version: available().version })}
          </p>
          <Show
            when={available().installable}
            fallback={
              <p class="text-xs text-muted-foreground">
                {t("ABOUT.UPDATE_VIA_PACKAGE_MANAGER")}
              </p>
            }
          >
            <button
              type="button"
              disabled={installing()}
              onClick={install}
              class="inline-flex items-center justify-center rounded-sm border border-border bg-primary px-2.5 py-1.5 text-xs font-bold text-primary-foreground hover:bg-primary/80 disabled:opacity-60"
            >
              {installing() ? t("ABOUT.UPDATING") : t("ABOUT.UPDATE_NOW")}
            </button>
          </Show>
          <Show when={error()}>
            <p class="text-xs text-red-500">{error()}</p>
          </Show>
        </div>
      )}
    </Show>
  );
};
