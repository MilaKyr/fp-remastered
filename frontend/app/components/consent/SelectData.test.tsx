import '@testing-library/jest-dom'
import { renderLight, screen, renderDark } from '@/test-utils';
import { DataSelection } from './SelectData';
import { Client } from '../types';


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

describe('ConsentHeader renders', () => {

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

        const fakeClient: Client = {
             scopes: fakeClientClaims,
              rp: {
                id: "id",
                name: "name",
                logo: "logo",
                key: "key",
              }
        }
        const { container } = renderLight(
            <DataSelection client={fakeClient} selectedProfile={undefined} selectedClaims={new Set()} setSelectedClaims={() => {}}/>)
        expect(container).toMatchSnapshot()
    });

    it('has step2 icon', () => {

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

        const fakeClient: Client = {
             scopes: fakeClientClaims,
              rp: {
                id: "id",
                name: "name",
                logo: "logo",
                key: "key",
              }
        }
        renderLight(<DataSelection client={fakeClient} selectedProfile={undefined} selectedClaims={new Set()} setSelectedClaims={() => {}}/>)
        
        const icon = screen.getByLabelText("Step 2");
        expect(icon).toBeVisible();
    });


    it('has text', () => {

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

        const fakeClient: Client = {
             scopes: fakeClientClaims,
              rp: {
                id: "id",
                name: "name",
                logo: "logo",
                key: "key",
              }
        }
        renderLight(<DataSelection client={fakeClient} selectedProfile={undefined} selectedClaims={new Set()} setSelectedClaims={() => {}}/>)
        
        const logo = screen.getByText("What would you like to share with name");
        expect(logo).toBeVisible();
    });


})