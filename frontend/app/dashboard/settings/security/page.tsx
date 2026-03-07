'use client'

import { Tabs, } from "@mantine/core";
import { IconKeyFilled, IconAuth2fa, IconHistory } from "@tabler/icons-react";
import PasswordTab from "@/app/components/security/PasswordTab";
import React from "react";
import { LoginHistory } from "@/app/components/security/LoginHistory";
import { TwoFactorAuthenticationTab } from "@/app/components/security/TwoFactorAuth";
import { OnboardingTour } from "@gfazioli/mantine-onboarding-tour";

export default function Security() {

  const [activeTab, setActiveTab] = React.useState<string | null>('Password');

  return (
    <Tabs id="security_tabs" radius="md" variant="outline" value={activeTab} onChange={setActiveTab}>
      <Tabs.List >
        <Tabs.Tab value="Password" leftSection={<IconKeyFilled size={18} aria-label="Key icon"/>}>
          Password
        </Tabs.Tab>
        <OnboardingTour.Target id='step-7'>
          <Tabs.Tab aria-labelledby="security_tabs" value="Two-step-authentication" leftSection={<IconAuth2fa size={18} aria-label="Two-factor authentication icon"/>}>
            Two-step authentication
          </Tabs.Tab>
        </OnboardingTour.Target>
        <Tabs.Tab value="Login-history" leftSection={<IconHistory size={18} aria-label="History icon"/>} >
          Login history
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