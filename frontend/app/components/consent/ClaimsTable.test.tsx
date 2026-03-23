import '@testing-library/jest-dom'
import { renderLight, screen, renderDark } from '@/test-utils';
import { ClaimsTable } from './ClaimsTable';


jest.mock("next/navigation", () => ({
    useRouter() {
        return {
            prefetch: () => null
        };
    },
    useSearchParams() {
        return {
            get: () => null
        };
    }
}));


describe('ClaimsTable renders', () => {

    it('renders correctly', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        const { container } = renderLight(
            <ClaimsTable
                clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)
        expect(container).toMatchSnapshot()
    });

    it('select all column name is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)
    
        const label = screen.getByText("Data you'll share");
        expect(label).toBeVisible();


    });

    it('select all scope name is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Scope");
        expect(scope).toBeVisible();
    });


     it('select all photo is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Photo");
        expect(scope).toBeVisible();
    });



    it('select all name is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Name");
        expect(scope).toBeVisible();
    });


     it('select all gender is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Gender");
        expect(scope).toBeVisible();
    });

     it('select all occupation is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Occupation");
        expect(scope).toBeVisible();
    });

     it('select all phone is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Phone");
        expect(scope).toBeVisible();
    });

     it('select all company is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Company");
        expect(scope).toBeVisible();
    });

     it('select all surname is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Surname");
        expect(scope).toBeVisible();
    });

     it('select all email is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Email");
        expect(scope).toBeVisible();
    });

     it('select all username is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Username");
        expect(scope).toBeVisible();
    });

     it('select all date_of_birth is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Date of birth");
        expect(scope).toBeVisible();
    });

     it('select all title is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Title");
        expect(scope).toBeVisible();
    });

     it('select all address is visible', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<ClaimsTable clientName={"Company test"} selectedProfile={undefined} scopes={fakeClientClaims} setSelectedClaims={() => { }} selectedClaims={new Set()} />)

        const scope = screen.getByText("Address");
        expect(scope).toBeVisible();

        const country = screen.getByText("Country");
        expect(country).toBeVisible();

        const city = screen.getByText("City");
        expect(city).toBeVisible();

        const street = screen.getByText("Street name");
        expect(street).toBeVisible();

        const street_number = screen.getByText("Street number");
        expect(street_number).toBeVisible();
    });
    

})