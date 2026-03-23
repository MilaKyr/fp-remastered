import { ActionIcon, Avatar, Box, Group, Text, Tooltip } from '@mantine/core';
import { DashboardUser } from '@/app/components/dashboard/types';
import { base64Image, getAvatarName, getUserName } from '@/app/components/utils';
import { IconLogout } from '@tabler/icons-react';

// Hold user basic information and logout function
interface UserButtonInfo {
  user: DashboardUser
  onLogout: () => void;
}

/**
 * User Button
 * @param props UserButtonInfo
 * @returns renders copy button
 */

export const UserButton = (props: UserButtonInfo) => {
  // get user's avatar if available
  let avatar_name = getAvatarName(props.user);
  // get user's name to be displayed in the button
  let name = getUserName(props.user);

  return (
    <Group justify='space-between' px={15} py={5}>
      <Group>
        <Avatar
          alt='Avatar'
          name={avatar_name}
          radius="xl"
          src={props.user.photo && base64Image(props.user.photo)}
        />
        <Box w={150}>
          <Tooltip label={name}>
            <Text truncate="end" size="sm" fw={500}>{name}</Text>
          </Tooltip>
        </Box>




      </Group>
      <Tooltip label="Logout">
        <ActionIcon
          aria-label='Logout'
          onClick={props.onLogout}
          m={10}
          variant="transparent">
          <IconLogout size={18} color={'#c92a2a'} aria-label="Logout icon" />
        </ActionIcon>
      </Tooltip>
    </Group>

  )
};
