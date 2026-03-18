import '@testing-library/jest-dom'
import { renderLight, renderDark, screen } from '../../../test-utils';
import InfoIcon from './InfoIcon';

describe('InfoIcon component', () => {
  it('renders an icon', () => {
    renderLight(<InfoIcon label="test" iconSize={16}/>);

    const icon = screen.getByLabelText('Information icon');
    expect(icon).toBeInTheDocument()
  })
})


describe('InfoIcon component', () => {
  it('renders a dark icon', () => {
    renderDark(<InfoIcon label="test" iconSize={16}/>);

    const icon = screen.getByLabelText('Information icon');
    expect(icon).toBeInTheDocument()
  })
})
