import '@testing-library/jest-dom'
import { InformationSection } from './InformationSection';
import { renderLight, screen } from '@/test-utils';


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


describe('InformationSection renders', () => {
    it('renders correctly', () => {
        const { container } = renderLight(<InformationSection secret={"super-secret"} authMethod={"Secret JWT"}/>)
        expect(container).toMatchSnapshot()
    });

    it('renders correctly with Private JWT', () => {
        const { container } = renderLight(<InformationSection secret={"super-secret"} authMethod={"Private JWT"}/>)
        expect(container).toMatchSnapshot()
    });

    it(' has a download icon', () => {
        renderLight(<InformationSection secret={"super-secret"} authMethod={"Secret JWT"}/>)
    
        const icon = screen.getByText('Your Client ID');
    
        expect(icon).toBeVisible();
    
      })

      it(' has a download icon  with Private JWT', () => {
        renderLight(<InformationSection secret={"super-secret"} authMethod={"Private JWT"}/>)
    
        const icon = screen.getByText('Your Client ID');
    
        expect(icon).toBeVisible();
    
      })

      it(' has an secret visible', () => {
        renderLight(<InformationSection secret={"super-secret"} authMethod={"Secret JWT"}/>)
    
        const icon = screen.getByText('Your Client Secret');
    
        expect(icon).toBeVisible();
    
      })

})