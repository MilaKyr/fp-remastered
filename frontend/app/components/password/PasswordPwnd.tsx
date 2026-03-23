import { Button, Group, Text } from "@mantine/core";
import React from "react";
import { useThrottledCallback } from '@tanstack/react-pacer'
import { FaCheckCircle } from "react-icons/fa";
import { CgDanger } from "react-icons/cg";
import { useDisclosure } from "@mantine/hooks";
import { checkBreach } from "@/app/(auth)/register/utils";
/**
 * Password checker with Have I Been Pwned
 * @param password password 
 */
const PasswordPwnd = (props: { password: string }) => {
  // password breach status
  const [passwordBreachedStatus, setPasswordBreachedStatus] = React.useState('unchecked');
  // indicator if password was checked
  const [passwordChecked, setPasswordCheckedd] = React.useState(false);
  // indicator if too many requests were sent
  const [tooMuchPwnd, handlerTooMuchPwnd] = React.useState<boolean>(false);
  // loading state of the button
  const [loading, { open, close }] = useDisclosure(false);

  const checkPwned = async () => {
    if (props.password.length > 0) {
      open();
      const isBrached = await checkBreach(props.password);
      setPasswordBreachedStatus(isBrached ? "breached" : "unbreached");
      setPasswordCheckedd(true);
      close();
    }
  }

  // Throttling function for Have I Been Pwnd breaches check
  // Checks how many time the function was called, and increases the wait time or blocks altogether
  const pwndThrottler = useThrottledCallback(async () => await checkPwned(), {
    // Dynamic wait time based on execution count
    wait: (throttler) => {
      return throttler.store.state.executionCount * 100 // Increase wait time with each execution
    },
    // Dynamic enabled state based on execution count
    enabled: (throttler) => {
      if (throttler.store.state.executionCount >= 50) {
        handlerTooMuchPwnd(true);
      }
      return throttler.store.state.executionCount < 50 // Disable after 50 executions
    }
  });

  return (
    <>
      <Button variant="light"
        disabled={props.password.length == 0 || tooMuchPwnd}
        loading={loading}
        onClick={pwndThrottler}
      >
        Check password in known breaches
      </Button>
      {passwordChecked ? (
        <Group gap={5}>
          {passwordBreachedStatus === "unbreached" ? <FaCheckCircle color={"green"} /> : <CgDanger color="red" />}
          <Text
            size="sm"
            c={passwordBreachedStatus === "unbreached" ? "green" : "red"}>
            {passwordBreachedStatus === "unbreached" ? "✨ No breaches!" : "Breached! Please, create another password"}
          </Text>
        </Group>
      )
        : null}
    </>
  )
}

export { PasswordPwnd };
