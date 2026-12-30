import { mount } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import { hasChosenLocale, locale, setLocale } from "@/i18n";

import LanguageButton from "./LanguageButton.vue";

describe("LanguageButton", () => {
  afterEach(() => setLocale("en"));

  it("offers the other language and switches to it, there and back", async () => {
    setLocale("en");
    const button = mount(LanguageButton);
    expect(button.text()).toBe("ru");
    await button.trigger("click");
    expect([locale.value, hasChosenLocale(), button.text()]).toEqual(["ru", true, "en"]);
    await button.trigger("click");
    expect(locale.value).toBe("en");
  });
});
