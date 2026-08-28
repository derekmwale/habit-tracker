// UI utilities for rendering pages and managing modals
export class UIManager {
    constructor() {
        this.appElement = document.getElementById('app');
    }

    /**
     * Render a template by ID
     */
    renderTemplate(templateId) {
        const template = document.getElementById(templateId);
        if (!template) {
            console.error(`Template ${templateId} not found`);
            return null;
        }
        const clone = template.content.cloneNode(true);
        this.appElement.innerHTML = '';
        this.appElement.appendChild(clone);
        return clone;
    }

    /**
     * Show a modal
     */
    showModal(modalId) {
        let modal = document.getElementById(modalId);
        if (!modal) {
            const template = document.getElementById(modalId);
            if (!template) return;
            const clone = template.content.cloneNode(true);
            document.body.appendChild(clone);
            modal = document.getElementById(modalId);
        }
        modal.classList.add('active');
    }

    /**
     * Hide a modal
     */
    hideModal(modalId) {
        const modal = document.getElementById(modalId);
        if (modal) {
            modal.classList.remove('active');
        }
    }

    /**
     * Show toast notification
     */
    showToast(message, type = 'info', duration = 3000) {
        const container = document.getElementById('toast-container');
        const toast = document.createElement('div');
        toast.className = `toast ${type}`;
        toast.textContent = message;
        container.appendChild(toast);

        setTimeout(() => {
            toast.remove();
        }, duration);
    }

    /**
     * Clear all modals
     */
    clearModals() {
        document.querySelectorAll('.modal').forEach(modal => {
            this.hideModal(modal.id);
        });
    }
}

export class DOMUtils {
    /**
     * Format date to readable format
     */
    static formatDate(dateString) {
        const date = new Date(dateString);
        return date.toLocaleDateString('en-US', {
            year: 'numeric',
            month: 'short',
            day: 'numeric',
        });
    }

    /**
     * Get form data as object
     */
    static getFormData(formElement) {
        const data = new FormData(formElement);
        const obj = {};
        for (const [key, value] of data) {
            obj[key] = value;
        }
        return obj;
    }

    /**
     * Set form data from object
     */
    static setFormData(formElement, data) {
        for (const [key, value] of Object.entries(data)) {
            const field = formElement.elements[key];
            if (field) {
                field.value = value;
            }
        }
    }

    /**
     * Clear form
     */
    static clearForm(formElement) {
        formElement.reset();
    }

    /**
     * Show/hide element
     */
    static setDisplay(element, visible) {
        if (visible) {
            element.style.display = '';
        } else {
            element.style.display = 'none';
        }
    }

    /**
     * Set element text content
     */
    static setText(selector, text) {
        const element = document.querySelector(selector);
        if (element) {
            element.textContent = text;
        }
    }

    /**
     * Add event listener with cleanup
     */
    static on(selector, event, handler) {
        const element = typeof selector === 'string' ? document.querySelector(selector) : selector;
        if (element) {
            element.addEventListener(event, handler);
        }
        return () => {
            if (element) {
                element.removeEventListener(event, handler);
            }
        };
    }

    /**
     * Add event listener to all matching elements
     */
    static onAll(selector, event, handler) {
        document.querySelectorAll(selector).forEach(element => {
            element.addEventListener(event, handler);
        });
    }

    /**
     * Find closest parent with selector
     */
    static closest(element, selector) {
        return element.closest(selector);
    }
}

export class StateManager {
    constructor() {
        this.state = {
            user: null,
            habits: [],
            currentHabit: null,
            statistics: null,
        };
    }

    setState(updates) {
        this.state = { ...this.state, ...updates };
    }

    getState() {
        return this.state;
    }

    clear() {
        this.state = {
            user: null,
            habits: [],
            currentHabit: null,
            statistics: null,
        };
    }
}
