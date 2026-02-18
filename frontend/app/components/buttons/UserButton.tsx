import { ActionIcon, Avatar, Group, Text, Tooltip } from '@mantine/core';
import { DashboardUser } from '@/app/components/dashboard/types';
import { getAvatarName, getUserName } from '@/app/components/utils';
import { IconLogout } from '@tabler/icons-react';

interface UserButtonInfo {
  user: DashboardUser
  onLogout: () => void;
}

export const UserButton = (props: UserButtonInfo) => {
  let avatar_name = getAvatarName(props.user);
  let name = getUserName(props.user);
  return (
    <Group justify='space-between' px={15} py={5}>
      <Group>
        <Avatar
          name={avatar_name}
          radius="xl"
          src={`data:image/jpg;base64,${props.user.photo}`}
        />
        <Text size="sm" fw={500}>{name}</Text>
      </Group>
      <Tooltip label="Logout">
        <ActionIcon onClick={props.onLogout}
          m={10}
          variant="transparent">
          <IconLogout size={18} color={'#c92a2a'} />
        </ActionIcon>
      </Tooltip>
    </Group>

  )
};
