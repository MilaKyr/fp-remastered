import '@testing-library/jest-dom'
import { renderLight, screen, renderDark } from '@/test-utils';
import { VerificationStatus } from '@/app/business/types';
import { VerificationAlert } from './Alerts';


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


describe('VerificationAlert renders', () => {
    it(' in review renders correctly', () => {
        const { container } = renderLight(<VerificationAlert status={VerificationStatus.InReview}/>)
        expect(container).toMatchSnapshot()
    });

     it('veirified renders correctly', () => {
        const { container } = renderLight(<VerificationAlert status={VerificationStatus.Verified}/>)
        expect(container).toMatchSnapshot()
    });

     it('Denied renders correctly', () => {
        const { container } = renderLight(<VerificationAlert status={VerificationStatus.Denied}/>)
        expect(container).toMatchSnapshot()
    });

     it('VerificationNeeded renders correctly', () => {
        const { container } = renderLight(<VerificationAlert status={VerificationStatus.Needed}/>)
        expect(container).toMatchSnapshot()
    });


     it('In review has a alert icon', () => {
        renderLight(<VerificationAlert status={VerificationStatus.InReview}/>)
    
        const icon = screen.getByLabelText('Information needed');
    
        expect(icon).toBeVisible();
    });

     it('veirified has a alert icon', () => {
        renderLight(<VerificationAlert status={VerificationStatus.Verified}/>)
        const icon = screen.getByLabelText('Done');
    
        expect(icon).toBeVisible();
    });

     it('Denied  has a alert icon', () => {
        renderLight(<VerificationAlert status={VerificationStatus.Denied}/>)
        const icon = screen.getByLabelText('Failed');
    
        expect(icon).toBeVisible();
    });

     it('Needed  has a alert icon', () => {
        renderLight(<VerificationAlert status={VerificationStatus.Needed}/>)
        const icon = screen.getByLabelText('Exclamation');
    
        expect(icon).toBeVisible();

    });

   

    it('In review has proper title', () => {
        renderLight(<VerificationAlert status={VerificationStatus.InReview}/>)
    
        const title = screen.getByText('Verification is in progress');
    
        expect(title).toBeVisible();
    });

     it('veirified has proper title', () => {
        renderLight(<VerificationAlert status={VerificationStatus.Verified}/>)
        const title = screen.getByText('Succefully verified');
    
        expect(title).toBeVisible();
    });

     it('Denied  has proper title', () => {
        renderLight(<VerificationAlert status={VerificationStatus.Denied}/>)
        const title = screen.getByText('Failed verification');
    
        expect(title).toBeVisible();
    });

     it('Needed  has proper title', () => {
        renderLight(<VerificationAlert status={VerificationStatus.Needed}/>)
        const title = screen.getByText('Verification needed');
    
        expect(title).toBeVisible();

    });



    it('In review has proper text', () => {
        renderLight(<VerificationAlert status={VerificationStatus.InReview}/>)
    
        const txt = screen.getByText("Upon completion, you'll be notified by email.");
    
        expect(txt).toBeVisible();
    });

     it('veirified has proper text', () => {
        renderLight(<VerificationAlert status={VerificationStatus.Verified}/>)
        const txt = screen.getByText("You're all operational.");
    
        expect(txt).toBeVisible();
    });

     it('Denied  has proper text', () => {
        renderLight(<VerificationAlert status={VerificationStatus.Denied}/>)
        const txt = screen.getByText('Your verification failed. More details can be found in your email.');
    
        expect(txt).toBeVisible();
    });


})