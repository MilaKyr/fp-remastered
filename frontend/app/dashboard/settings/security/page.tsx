'use client'

import { Tabs, Text } from "@mantine/core";
import { IconCookieFilled, IconKeyFilled, IconAuth2fa, IconHistory } from "@tabler/icons-react";
import PasswordTab from "@/app/components/security/PasswordTab";
import React from "react";
import { SessionTab } from "@/app/components/security/SessionTab";
import { LoginHistory } from "@/app/components/security/LoginHistory";
import { TwoFactorAuthenticationTab } from "@/app/components/security/TwoFactorAuth";

export default function Security() {

  const [activeTab, setActiveTab] = React.useState<string | null>('Password');

  return (
    <Tabs radius="md" variant="outline" value={activeTab} onChange={setActiveTab}>
      <Tabs.List >
        <Tabs.Tab value="Password" leftSection={<IconKeyFilled size={18} />}>
          Password
        </Tabs.Tab>
        <Tabs.Tab value="Session" leftSection={<IconCookieFilled size={18} />}>
          <Text >Session</Text>
        </Tabs.Tab>
        <Tabs.Tab value="Two-step authentication" leftSection={<IconAuth2fa size={18} />}>
          Two-step authentication
        </Tabs.Tab>

        <Tabs.Tab value="Login history" leftSection={<IconHistory size={18} />} >
          Login history
        </Tabs.Tab>

      </Tabs.List>

      <Tabs.Panel value="Password">
        <PasswordTab />
      </Tabs.Panel>

      <Tabs.Panel value="Session">
        <SessionTab />
      </Tabs.Panel>

      <Tabs.Panel value="Two-step authentication">
        <TwoFactorAuthenticationTab />
      </Tabs.Panel>


      <Tabs.Panel value="Login history">
        <LoginHistory />
      </Tabs.Panel>
    </Tabs>
  )
}