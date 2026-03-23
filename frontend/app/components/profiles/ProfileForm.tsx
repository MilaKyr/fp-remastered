import React from "react";
import 'dayjs/locale/en';
import useSWR from "swr";
import dayjs from 'dayjs';
import {
  Text,
  Select, TextInput,
  Stack, Group,
  Button,
} from "@mantine/core";
import { IconMail } from '@tabler/icons-react';
import { DatePickerInput } from '@mantine/dates';
import 'react-international-phone/style.css';
import { PhoneInput } from 'react-international-phone';
import { getCountries } from "@yusifaliyevpro/countries";
import { useForm, matches, isNotEmpty } from '@mantine/form';
import { decryptProfile, encryptProfile } from "@/app/actions/crypto";
import { fetcher } from "@/app/fetcher";
import { createNewProfile, getProfile, updateProfile } from "@/app/(auth)/utils";
import { FormValues } from "@/app/components/profiles/types";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { useRouter } from "next/navigation";
import { UploadAvatar } from "../DropZoneAvatar";
import { randomUser } from "./random";
import { faker } from "@faker-js/faker";

// Titles 
const titles = ['Mrs.', 'Mr.', 'Ms.', 'Dr.', 'Madam', "Miss", 'Prof.'];


/**
 * Form for profile
 * @param id profile ID, optional. If not present, the new profile is created
 * @param required set of claims that are required. Used on the consent page
 * @param onSelect function that is called when profile is selected
 * @param submitLabel label for submit button
 * @returns 
 */
export function ProfileForm(props: {
  id?: string,
  required?: Set<string>,
  onSelect?: (id: string) => void,
  submitLabel: string
}) {
  // router for redirection
  const router = useRouter();
  // user's categories
  const { data: categories, error, isLoading: loadingCategories } = useSWR("/api/config/profile_categories", fetcher);
  // list of countries
  const [countries, setCountries] = React.useState<string[]>();
  // indicator if data is fetching
  const [isLoading, setLoading] = React.useState(true);
  // date of birth in the profile
  const [dateofBirth, setDateofBirth] = React.useState<string | null>(null);
  // submit button loading state
  const [loadingBtn, setLoadingBtn] = React.useState(false);

  React.useEffect(() => {
    async function init() {
      // get countries names
      const independent = await getCountries({
        independent: true,
        fields: ["name", "flag", "idd"]
      });
      let countries_: string[] = [];
      independent?.forEach((country) => {
        countries_.push(country.name.common);
      });
      setCountries(countries_);
    }

    // f
    /**
     * Fetched the profile is profile ID is provided
     * and initialise the form
     * @param id profile ID
     */
    async function setProfile(id: string) {
      let profile = await getProfile(id);
      let decrypted = await decryptProfile(profile);

      if (decrypted) {
        if (decrypted.date_of_birth?.value) {
          setDateofBirth(decrypted.date_of_birth?.value);
        }
        form.initialize({
          category: typeof (decrypted.category) === 'string' ? decrypted.category : '',
          categoryOther: '',
          username: decrypted.username?.value || '',
          gender: decrypted.gender?.value || '',
          email: decrypted.email?.value || '',
          title: decrypted.title?.value || '',
          name: decrypted.name?.value || '',
          surname: decrypted.surname?.value || '',
          dateOfBirth: dayjs(decrypted.date_of_birth?.value).toString() || '',
          phone: decrypted.phone?.value || '',
          addressCountry: decrypted.address?.value?.country || '',
          addressCity: decrypted.address?.value?.city || '',
          addressStreet: decrypted.address?.value?.street || '',
          addressNumber: decrypted.address?.value?.street_number || '',
          occupation: decrypted.occupation?.value || '',
          company: decrypted.company?.value || '',
          photo: decrypted.photo?.value || ''
        });
        setLoading(false);
      } else {
        router.push("/login?callbackUrl=/dashboard");
      }
    }
    init();
    if (props.id) {
      setProfile(props.id);
    } else {
      setLoading(false);
    }
  }, [])

  // profile form
  const form = useForm({
    mode: "uncontrolled",
    onSubmitPreventDefault: 'always',
    initialValues: {
      category: '',
      categoryOther: '',
      gender: '',
      username: '',
      email: '',
      title: '',
      name: '',
      surname: '',
      dateOfBirth: '',
      phone: '',
      addressCountry: '',
      addressCity: '',
      addressStreet: '',
      addressNumber: '',
      occupation: '',
      company: '',
      photo: '',
    },
    clearInputErrorOnChange: true,
    validateInputOnChange: true,
    // profile validation rules
    validate: {
      category: isNotEmpty("Cannot be empty"),
      email: matches(/^$|^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/, "Invalid email"),
      title: (value) => (props.required && props.required.has("title") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      name: (value) => (props.required && props.required.has("name") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      gender: (value) => (props.required && props.required.has("gender") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      photo: (value) => (props.required && props.required.has("photo") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      username: (value) => (props.required && props.required.has("username") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      surname: (value) => (props.required && props.required.has("surname") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      dateOfBirth: (value) => (props.required && props.required.has("date_of_birth") && (!value || value === null)) ? "Cannot be empty" : (dayjs(value) > dayjs().subtract(18, 'year')) ? "You cannot be younger than 18, right? RIGHT???" : null,
      phone: (value) => (props.required && props.required.has("phone") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      addressCountry: (value) => (props.required && props.required.has("country") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      addressCity: (value) => (props.required && props.required.has("city") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      addressStreet: (value) => (props.required && props.required.has("street") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      addressNumber: (value) => (props.required && props.required.has("street_number") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      occupation: (value) => (props.required && props.required.has("occupation") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      company: (value) => (props.required && props.required.has("company") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
    }

  });


  // submit the profile to the backend
  const submit = async (values: FormValues) => {
    setLoadingBtn(true);
    try {
      // clean the phone if only the prefix is provided
      if (values.phone.startsWith("+") && values.phone.length <= 4) {
        values.phone = '';
      }
      // if profile was edited, ecrypt it and update
      if (props.id) {
        const profile = await encryptProfile(values);
        if (profile) {
          const status = await updateProfile(props.id, profile);
          if (status === "success") {
            if (props.onSelect) {
              props.onSelect(props.id);
            }
          }
        }
        // otherwise, encrypt and create a new one
      } else {
        const newProfile = await encryptProfile(values);
        if (newProfile) {
          const id = await createNewProfile(newProfile);
          if (props.onSelect) {
            props.onSelect(id);
          }
        }
      }
    } finally {
      setLoadingBtn(false);
    }

  }

  // updates date of birth on user's selection
  const updateDate = (value: string | null) => {
    setDateofBirth(value);
    if (value !== null) {
      form.setFieldValue("dateOfBirth", value);
    }

  }

  // Prefills with random data
  const setRandomValues = async () => {
    setLoading(true);
    // select all possible fields
    const fields = ["login", "title", "name",
      "surname", "gender", "picture", "phone",
      "dob", "location", "occupation", "company"];
    const user = await randomUser(fields);
    if (user) {
      // add occupation is needed
      if (fields.includes("occupation")) {
        user.occupation = faker.person.jobTitle();
      }
      // ass company if needed
      if (fields.includes("company")) {
        user.company = faker.company.name();
      }
      // fill the form
      form.setValues({
        "category": "Random",
        categoryOther: '',
        "gender": user.gender || '',
        "username": user.login?.username || '',
        "email": '',
        "title": user.name?.title || '',
        "name": user.name?.first || '',
        "surname": user.name?.last || '',
        "dateOfBirth": dayjs(user.dob?.date).format("DD MMM, YYYY"),
        "phone": '',
        "addressCountry": user.location?.country || '',
        "addressCity": user.location?.city || '',
        "addressStreet": user.location?.street.name || '',
        "addressNumber": user.location?.street.number || '',
        "occupation": user.occupation || '',
        "company": user.company || '',
        "photo": user.picture?.thumbnail || '',
      });
      setDateofBirth(dayjs(user.dob?.date).format("DD MMM, YYYY"));
      setLoading(false);
    }

  }


  // show loading overlay during data fetching 
  if (isLoading || loadingCategories) return <LoadingOverlay />

  return (
    <Stack>
      <Group justify="flex-end">
        {!props.id && <Button onClick={setRandomValues} variant="outline">Fill with random data</Button>}
      </Group>
      <form onSubmit={form.onSubmit(submit)}>
        <Group justify="flex-end" mt={10} hiddenFrom="sm">
          <Button loading={loadingBtn} variant="filled" type={"submit"}>{props.submitLabel}</Button>
        </Group>
        <Stack gap={10}>
          {/* Category */}
          <Select
            required
            label="Profile category"
            placeholder="Pick category"
            defaultValue="General"
            data={categories && [...new Set(categories), "My custom category"]}
            key={form.key('category')}
            {...form.getInputProps('category')}
          />

          {form.values.category === 'My custom category' ? (
            <TextInput
              required
              maxLength={30}
              label="Your category"
              key={form.key('categoryOther')}
              {...form.getInputProps('categoryOther')}
              placeholder="My custom category"
            />) : null}

          {/* Username and email */}
          <Group grow justify="space-between">
            <Stack >
              <Group grow>
                <TextInput
                  maxLength={25}
                  required={props.required && props.required.has("username")}
                  key={form.key('username')}
                  {...form.getInputProps('username')}
                  label="Username" />
                <UploadAvatar initial={form.getValues().photo} form={form} />
              </Group>


              <TextInput
                maxLength={50}
                required={props.required && props.required.has("email")}
                leftSection={<IconMail size={16} aria-label="Icon email" />}
                placeholder="Email"
                key={form.key('email')}
                {...form.getInputProps('email')}
                label="Email" />
            </Stack>
          </Group>


          {/* Title and gender */}
          <Group grow align="stretch" justify="space-between">
            <Select
              required={props.required && props.required.has("title")}
              w={"47%"}
              data={titles}
              key={form.key('title')}
              {...form.getInputProps('title')}
              label="Title" />

            <Select
              required={props.required && props.required.has("gender")}
              w={"47%"}
              data={["male", "female", "non-binary"]}
              key={form.key('gender')}
              {...form.getInputProps('gender')}
              label="Gender" />
          </Group>

          {/* Name and surname */}
          <Group grow align="stretch" justify="space-between">
            <TextInput
              required={props.required && props.required.has("name")}
              key={form.key('name')}
              {...form.getInputProps('name')}
              label="Name" />

            <TextInput
              required={props.required && props.required.has("surname")}
              key={form.key('surname')}
              {...form.getInputProps('surname')}
              label="Surname" />
          </Group>



          {/* Occupation and company if professional category is selected  */}
          {form.values.category === "Professional" && (
            <TextInput
              required={props.required && props.required.has("occupation")}
              key={form.key('occupation')}
              {...form.getInputProps('occupation')}
              label="Occupation" />
          )}

          {form.values.category === "Professional" && (
            <TextInput
              required={props.required && props.required.has("company")}
              key={form.key('company')}
              {...form.getInputProps('company')}
              label="Company" />
          )}

          {/* Date of birth */}
          <DatePickerInput
            required={props.required && props.required.has("date_of_birth")}
            w={"41%"}
            valueFormat="DD MMM, YYYY"
            clearable
            minDate={dayjs().subtract(100, 'year').toString()}
            maxDate={dayjs().subtract(18, 'year').toString()}
            label="Date of birth"
            value={dateofBirth}
            onChange={updateDate}
            placeholder="Pick date"
            previousLabel="Previous"
            clearButtonProps={{
              'aria-label': 'Clear input',
            }}
          />



          <Stack pt={3} gap={1}>
            <Text size="sm">Phone number</Text>
            <PhoneInput
              inputProps={{ "aria-label": "phone" }}
              required={props.required && props.required.has("phone")}
              inputStyle={{ backgroundColor: "#2e2e2e", borderColor: '#404040', color: "#c6c6c6" }}
              key={form.key('phone')}
              {...form.getInputProps('phone')}
              placeholder="Enter phone number" />
          </Stack>



          <Stack>
            <Text>Address</Text>
            <Group align="stretch" justify="space-between">
              <Select
                required={props.required && props.required.has("country")}
                w={"50%"}
                label="Country"
                searchable
                key={form.key('addressCountry')}
                {...form.getInputProps('addressCountry')}
                placeholder="Your country"
                data={countries} />

              <TextInput
                required={props.required && props.required.has("city")}
                w={"46%"}
                key={form.key('addressCity')}
                {...form.getInputProps('addressCity')}
                label="City" />
            </Group>

            <Group align="stretch" justify="space-between">
              <TextInput
                required={props.required && props.required.has("street")}
                w={'71%'}
                key={form.key('addressStreet')}
                {...form.getInputProps('addressStreet')}
                label="Street" />
              <TextInput
                required={props.required && props.required.has("street_number")}
                w={'25%'}
                key={form.key('addressNumber')}
                {...form.getInputProps('addressNumber')}
                label="Number" />
            </Group>
          </Stack>

          <Group justify="flex-end" mt={10} visibleFrom="sm">
            <Button loading={loadingBtn} variant="filled" type={"submit"}>{props.submitLabel}</Button>
          </Group>
          
        </Stack>
      </form>
    </Stack>

  )
}
