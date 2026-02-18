import { Avatar, Stack, Table, Text, Title } from "@mantine/core"
import { ClaimStructure, Client, SharedProfileAPI } from "@/app/(auth)/utils"
import { UseFormReturnType } from "@mantine/form"
import { SharedClaims } from "@/app/components/consent/SharedData"

const ShowData = (props: {
    client: Client,
    selectedProfile: SharedProfileAPI,
    selectedClaims: Set<string>,
    setSelectedClaims: (claims: Set<string>) => void,
    addressForm: UseFormReturnType<any>
}) => {
    return (
        <>
            <Stack gap={1}>
                    <Title order={3}>Shared profile details</Title>
                    <Text size="sm" c="dimmed">You can choose what to revoke.</Text>
            </Stack>
            <SharedClaims
                addressForm={props.addressForm}
                setSelectedClaims={props.setSelectedClaims}
                selectedProfile={props.selectedProfile}
                scopes={props.client.scopes}
                selectedClaims={props.selectedClaims}
                clientName={props.client.rp.name} 
                />
        </>
    )
}

const ShowPrevData = (props: {
    client: Client,
    selectedProfile: SharedProfileAPI,
    selectedClaims: Set<string>,
}) => {

    const Row = (props: {
            disabled: boolean,
            scope: ClaimStructure | undefined,
            name: string,
            checked: boolean,
            ProfileValue: React.ReactElement | undefined | null,
        }) => {
            if (!props.scope) {
                return null;
            }
            let nameKey = props.name.toLocaleLowerCase();
            return (
                <Table.Tr >
                    <Table.Td>
                        <Stack gap={1}>
                            <Text>{props.name}</Text>
                            <Text size="sm" c="dimmed">{props.scope.purpose}</Text>
                        </Stack>
                    </Table.Td>
                    {props.ProfileValue && <Table.Td>{props.ProfileValue}</Table.Td>}
                
                </Table.Tr>
            )
        }
    

    return (
        <>
            <Stack gap={1}>
                    <Title order={3}>Shared profile details</Title>
            </Stack>
           <Table highlightOnHover withRowBorders={false}>
                       <Table.Thead>
                           <Table.Tr>
                           <Table.Th></Table.Th>
                           <Table.Th ></Table.Th>
                           </Table.Tr>
                       </Table.Thead>
                       <Table.Tbody>
                       <Row
                           scope={props.client.scopes.photo}
                           name="Photo"
                           checked={props.selectedClaims.has("photo") && props.selectedProfile?.photo !== undefined}
                           disabled={props.selectedProfile?.photo === undefined}
                           ProfileValue={props.selectedProfile && <Avatar src={props.selectedProfile?.photo?.value.startsWith("http") ? props.selectedProfile?.photo?.value : `data:image/jpeg;base64,${props.selectedProfile?.photo?.value}`} /> }
                       />
           
                       <Row
                           scope={props.client.scopes.name}
                           name="Name"
                           checked={props.selectedClaims.has("name") && props.selectedProfile?.name !== undefined}
                           disabled={!props.selectedProfile?.name}
                           ProfileValue={props.selectedProfile && <Text>{props.selectedProfile?.name?.value}</Text> }
                       />
           
                       <Row
                           scope={props.client.scopes.surname}
                           name="Surname"
                           checked={props.selectedClaims.has("surname") && props.selectedProfile?.surname !== undefined}
                           disabled={!props.selectedProfile?.surname}
                           ProfileValue={props.selectedProfile && <Text>{props.selectedProfile?.surname?.value}</Text>}
                       />
           
                       <Row
                           scope={props.client.scopes.date_of_birth}
                           name="Date of birth"
                           checked={props.selectedClaims.has("date of birth") && props.selectedProfile?.date_of_birth !== undefined}
                           disabled={props.selectedProfile?.date_of_birth === undefined}
                           ProfileValue={(props.selectedProfile ) && <Text>{props.selectedProfile.date_of_birth ? new Date(props.selectedProfile.date_of_birth?.value).toDateString(): undefined}</Text>}
                       />
           
           
                       <Row
                           scope={props.client.scopes.username}
                           name="Username"
                           checked={props.selectedClaims.has("username")  && props.selectedProfile?.username !== undefined}
                           disabled={props.selectedProfile?.username === undefined}
                           ProfileValue={props.selectedProfile && <Text>{props.selectedProfile?.username?.value}</Text>}
                       />
               
                       <Row
                           scope={props.client.scopes.email}
                           name="Email"
                           checked={props.selectedClaims.has("email") && props.selectedProfile?.email !== undefined}
                           disabled={props.selectedProfile?.email === undefined}
                           ProfileValue={props.selectedProfile && <Text>{props.selectedProfile.email?.value}</Text>}
                       />
           
           
                       {props?.client.scopes.address && <Table.Tr>
                           <Table.Td>
                               <Stack gap={1}>
                               <Text>Address</Text>
                               <Text size="sm" c="dimmed">{props.client.scopes.address.purpose}</Text>
                               </Stack>
                           </Table.Td>
                           {props.selectedProfile && <Table.Td></Table.Td>}
                           <Table.Td>
                            
                           </Table.Td>
                       </Table.Tr>
                       }
           
                   
           
                       {props?.client.scopes.address && <Table.Tr>
                           <Table.Td>
                               <Stack pl={15}>
                                   <Text>Country</Text>
                               </Stack>
                           </Table.Td>
                           {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.country}</Text></Table.Td>}
                           <Table.Td>
                              
                           </Table.Td>
                       </Table.Tr>
                       }
           
                       {props?.client.scopes.address && <Table.Tr>
                           <Table.Td>
                               <Stack pl={15}>
                                   <Text>City</Text>
                               </Stack>
                           </Table.Td>
                           {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.city}</Text></Table.Td>}
                           <Table.Td>
                            
                           </Table.Td>
                       </Table.Tr>
                       }
           
                       {props?.client.scopes.address && <Table.Tr>
                           <Table.Td>
                               <Stack pl={15}>
                                   <Text>Street name</Text>
                               </Stack>
                           </Table.Td>
                           {props.selectedProfile  && <Table.Td><Text>{props.selectedProfile.address?.value.street}</Text></Table.Td>}
                           <Table.Td>
                               
                           </Table.Td>
                       </Table.Tr>
                       }
           
                        {props?.client.scopes.address && <Table.Tr>
                           <Table.Td>
                               <Stack  pl={15}>
                                   <Text>Street number</Text>
                               </Stack>
                           </Table.Td>
                           {props.selectedProfile  && <Table.Td><Text>{props.selectedProfile.address?.value.street_number}</Text></Table.Td>}
                           <Table.Td>
                              
                           </Table.Td>
                       </Table.Tr>
                       }
                   </Table.Tbody>
                   </Table>
        </>
    )
}

export {ShowData, ShowPrevData};