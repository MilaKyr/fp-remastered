'use client'

import { Stack, Tabs, } from "@mantine/core";
import { IconKeyFilled, IconAuth2fa, IconHistory } from "@tabler/icons-react";
import PasswordTab from "@/app/components/security/PasswordTab";
import React from "react";
import { LoginHistory } from "@/app/components/security/LoginHistory";
import { TwoFactorAuthenticationTab } from "@/app/components/security/TwoFactorAuth";
import { OnboardingTour } from "@gfazioli/mantine-onboarding-tour";

/**
 * Security page
 */
export default function Security() {

  // current active tab's name
  const [activeTab, setActiveTab] = React.useState<string | null>('Password');

  return (
    <Tabs id="security_tabs" radius="md" variant="outline" value={activeTab} onChange={setActiveTab}>
      <Tabs.List >
        <Tabs.Tab value="Password" leftSection={<IconKeyFilled size={18} aria-label="Key icon" />}>
          Password
        </Tabs.Tab>
        <OnboardingTour.Target id='step-7'>
          <Stack>
            <Tabs.Tab aria-labelledby="security_tabs" value="Two-step-authentication" leftSection={<IconAuth2fa size={18} aria-label="Two-factor authentication icon" />} visibleFrom="sm">
              Two-step authentication
            </Tabs.Tab>
            <Tabs.Tab aria-labelledby="security_tabs" value="Two-step-authentication" leftSection={<IconAuth2fa size={15} aria-label="Two-factor authentication icon" />} hiddenFrom="sm">
              2FA
            </Tabs.Tab>
          </Stack>
        </OnboardingTour.Target>
        <Tabs.Tab value="Login-history" leftSection={<IconHistory size={18} aria-label="History icon" />} visibleFrom="sm">
          Login history
        </Tabs.Tab>
        <Tabs.Tab value="Login-history" leftSection={<IconHistory size={15} aria-label="History icon" />} hiddenFrom="sm">
          Login
        </Tabs.Tab>
      </Tabs.List>

      <Tabs.Panel value="Password">
        <PasswordTab />
      </Tabs.Panel>

      <Tabs.Panel value="Two-step-authentication">
        <TwoFactorAuthenticationTab />
      </Tabs.Panel>


      <Tabs.Panel value="Login-history">
        <LoginHistory />
      </Tabs.Panel>
    </Tabs>

  )
}