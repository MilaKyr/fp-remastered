import { Button, Group, Text } from "@mantine/core";
import React from "react";
import * as crypto from 'node:crypto';
import { useThrottledCallback } from '@tanstack/react-pacer'
import { FaCheckCircle } from "react-icons/fa";
import { CgDanger } from "react-icons/cg";
import { useDisclosure } from "@mantine/hooks";

const PasswordPwnd = (props: { password: string }) => {

  const [passwordBreachedStatus, setPasswordBreachedStatus] = React.useState('unchecked');
  const [passwordChecked, setPasswordCheckedd] = React.useState(false);
  const [tooMuchPwnd, handlerTooMuchPwnd] = React.useState<boolean>(false);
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

  function getPasswordHash(password: string): { prefix: string; suffix: string } {
    var shasum = crypto.createHash('sha1');
    shasum.update(password);
    let hashed = shasum.digest('hex');
    return { prefix: hashed.substring(0, 5), suffix: hashed.substring(5) }
  }

  function existsInBreach(suffix: string, data: string[]): boolean {
    let found = false;
    data.forEach((candidate: string) => {
      const info = candidate.split(":");
      if (info[0].toLowerCase() == suffix) {
        found = true;
      }
    });
    return found;
  }

  async function getPwned(hash: string): Promise<string[]> {
    let response = await fetch(`https://api.pwnedpasswords.com/range/${hash}`);
    let responseText = await response.text();
    return responseText.split("\n");
  }

  async function checkBreach(password: string): Promise<boolean> {
    const { prefix, suffix } = getPasswordHash(password);
    let data = await getPwned(prefix);
    let exists = existsInBreach(suffix, data);
    return exists;
  }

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
